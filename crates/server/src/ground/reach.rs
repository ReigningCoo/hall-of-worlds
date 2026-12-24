//! What lies in someone else's reach (companions' home plan PR 12a): a
//! hireling working at a craft on its owner's level uses what lies by it,
//! as a player uses what lies in theirs (`bags.rs`). Its quest finds are
//! never its own, so none count.

use shared::creature::Size;
use shared::id::Id;
use shared::item::Item;
use shared::spot::Spot;

use super::bags::bags_in_reach;
use crate::ServerWorld;
use crate::storage::SiteId;

/// Someone standing on a level's ground: its site (an inn room's own copy
/// for one in it), the level, where in units and how big.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Reach {
    pub(crate) site: SiteId,
    pub(crate) index: u32,
    pub(crate) at: Spot,
    pub(crate) size: Size,
}

impl Reach {
    /// The bag in reach `item` is in, nearest first.
    fn holding(self, world: &mut ServerWorld, item: Id) -> Option<Spot> {
        let level = world.site(self.site).levels.get(&self.index)?;
        let bags = &level.ground;
        (bags_in_reach(bags, self.size, self.at).into_iter())
            .find(|bag| bags[bag].iter().any(|one| one.id == item))
    }

    /// Everything lying in reach, stack by stack, nearest bags first.
    pub(crate) fn all(self, world: &mut ServerWorld) -> Vec<Item> {
        let Some(level) = world.site(self.site).levels.get(&self.index) else {
            return Vec::new();
        };
        (bags_in_reach(&level.ground, self.size, self.at).iter())
            .flat_map(|bag| level.ground[bag].iter().cloned())
            .collect()
    }

    /// `item` (its whole stack) as it lies in reach.
    pub(crate) fn lying(self, world: &mut ServerWorld, item: Id) -> Option<Item> {
        let bag = self.holding(world, item)?;
        let level = world.site(self.site).levels.get(&self.index)?;
        level.ground[&bag]
            .iter()
            .find(|one| one.id == item)
            .cloned()
    }

    /// Takes `item` (its whole stack) out of its bag in reach; a bag left
    /// empty goes.
    pub(crate) fn take(self, world: &mut ServerWorld, item: Id) -> Option<Item> {
        let bag = self.holding(world, item)?;
        let level = world.site_mut(self.site).levels.get_mut(&self.index)?;
        let pile = level.ground.get_mut(&bag)?;
        let place = pile.iter().position(|one| one.id == item)?;
        let taken = pile.remove(place);
        if pile.is_empty() {
            level.ground.remove(&bag);
        }
        Some(taken)
    }

    /// Puts `item` in place of the one with its id lying in reach.
    pub(crate) fn replace(self, world: &mut ServerWorld, item: Item) {
        let Some(bag) = self.holding(world, item.id) else {
            return;
        };
        let Some(level) = world.site_mut(self.site).levels.get_mut(&self.index) else {
            return;
        };
        let pile = level.ground.get_mut(&bag);
        if let Some(one) = pile.and_then(|pile| pile.iter_mut().find(|one| one.id == item.id)) {
            *one = item;
        }
    }
}
