//! What of an item is The Way Inn's (owner, 2026-12-24): things taken there
//! without paying are the inn's own, and so is what is made or poured from
//! them. They stay when their holder leaves (`strip_inns`), and are never
//! sold, traded or handed to a companion. A container and the drink in it are
//! marked apart, so an inn's drink poured into one's own cup leaves the cup.
//! What a vessel bought at the bar cost is kept on it: its deposit, paid back
//! for it empty.

use serde::{Deserialize, Serialize};

use super::{Inventory, Item, Placed};
use crate::pour::Held;

/// What of one item is The Way Inn's: nothing, for most.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfInn {
    /// The thing itself.
    pub own: bool,
    /// The drink in it, for a container of one.
    pub drink: bool,
    /// What was paid at the bar for the vessel alone, in copper: its deposit.
    pub deposit: Option<u32>,
}

impl Item {
    /// Marks it as the inn's own, with any drink in it.
    pub fn make_inns(&mut self) {
        self.inn.own = true;
        self.inn.drink = Held::of(self).is_some_and(|held| held.ml > 0);
    }

    /// Marks it as made from the inn's things: what is in a container, else
    /// all of it.
    pub fn made_from_inns(&mut self) {
        match Held::of(self) {
            Some(held) => self.inn.drink = held.ml > 0,
            None => self.inn.own = true,
        }
    }

    /// Whether what is made from it is the inn's: a container counts by the
    /// drink in it.
    pub fn makes_inns(&self) -> bool {
        match Held::of(self) {
            Some(_) => self.inn.drink,
            None => self.inn.own,
        }
    }

    /// The same with its drink's mark gone if it holds nothing now.
    pub fn drink_mark_kept(mut self) -> Self {
        self.inn.drink &= Held::of(&self).is_some_and(|held| held.ml > 0);
        self
    }

    /// Whether it, its drink, or anything in it or stacked on it is the inn's.
    pub fn holds_inns(&self) -> bool {
        self.inn.own
            || self.inn.drink
            || (self.contents.iter()).any(|placed| placed.item.holds_inns())
            || self.above.iter().any(Item::holds_inns)
    }

    /// What the bar pays back for all of it: its deposit, for an empty vessel
    /// bought there. `None` for anything else, or a stack with any in it.
    pub fn deposit_back(&self) -> Option<u64> {
        let back = |one: &Item| {
            let empty = one.vessel().is_some_and(|vessel| vessel.is_empty());
            one.inn.deposit.filter(|_| empty && !one.inn.own)
        };
        self.members().map(|one| back(one).map(u64::from)).sum()
    }

    /// Itself without anything of the inn's: `None` if all of it was. An
    /// inn's drink goes from its container, which stays.
    pub fn without_inns(mut self) -> Option<Item> {
        strip_placed(&mut self.contents);
        let above = std::mem::take(&mut self.above);
        let mut left = (std::iter::once(self).chain(above))
            .filter(|one| !one.inn.own)
            .map(Item::poured_away);
        let mut stack = left.next()?;
        stack.above = left.collect();
        Some(stack)
    }

    /// Emptied, if the drink in it is the inn's.
    fn poured_away(self) -> Item {
        match self.inn.drink {
            true => crate::cooking::drawn(&self, u32::MAX),
            false => self,
        }
    }
}

/// Takes everything of the inn's out of `placed`: whether anything was.
pub fn strip_placed(placed: &mut Vec<Placed>) -> bool {
    if !placed.iter().any(|one| one.item.holds_inns()) {
        return false;
    }
    let all = std::mem::take(placed);
    placed.extend(all.into_iter().filter_map(
        |Placed {
             item,
             x,
             y,
             rotation,
         }| {
            let item = item.without_inns()?;
            Some(Placed {
                item,
                x,
                y,
                rotation,
            })
        },
    ));
    true
}

/// The same for loose things: bags on the ground, what is worn.
pub fn strip_loose(items: &mut Vec<Item>) -> bool {
    if !items.iter().any(Item::holds_inns) {
        return false;
    }
    let all = std::mem::take(items);
    items.extend(all.into_iter().filter_map(Item::without_inns));
    true
}

impl Inventory {
    /// Takes everything of the inn's out of it, wherever it is: carried, in
    /// bags, worn or in the bin. Whether anything was.
    pub fn strip_inns(&mut self) -> bool {
        let mut bin: Vec<Item> = self.bin.take().into_iter().collect();
        let binned = strip_loose(&mut bin);
        self.bin = bin.pop();
        let carried = strip_placed(&mut self.items);
        let worn = strip_loose(&mut self.worn);
        binned || carried || worn
    }
}

#[cfg(test)]
mod tests;
