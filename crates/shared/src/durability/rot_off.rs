//! A rotten one splitting off (owner, 2026-12-15): in a stack of separate
//! items that decay, each with its own condition (butchered parts), one
//! reaching 0% comes off on its own and spoils, leaving the rest whole. It
//! goes into free room in the same grid, else its player drops it; on the
//! ground it joins the same pile. Counted stacks share one condition and
//! still spoil whole.

use super::lifetime;
use super::spoiled::spoil;
use crate::id::Id;
use crate::item::{Holder, Inventory, Item, Placed, Rotation};

/// A rotten item taken off a stack and spoiled, to be put in the grid the
/// stack lay in: inside the bag `inside`, or (`None`) the grid holding the
/// stack itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Rotted {
    pub inside: Option<Id>,
    pub item: Item,
}

/// Whether this one has rotted away.
fn rotten(item: &Item) -> bool {
    item.condition.is_broken() && lifetime(item).is_some()
}

/// Spoils what has rotted in the stack `item`: the whole of it if it is
/// counted or all rotten (`true`, nothing to put anywhere), else only the
/// rotten ones, taken off as one spoiled item (`Some`). The stack keeps
/// its id, whichever stays at the bottom.
pub(super) fn rot(item: &mut Item) -> (bool, Option<Item>) {
    if !item.members().any(rotten) {
        return (false, None);
    }
    if item.is_counted() || item.members().all(rotten) {
        spoil(item);
        return (true, None);
    }
    let stack_id = item.id;
    let above = std::mem::take(&mut item.above);
    let bottom = std::mem::replace(item, Item::new(Id::NOBODY, item.kind));
    let (mut gone, mut kept): (Vec<Item>, Vec<Item>) =
        std::iter::once(bottom).chain(above).partition(rotten);
    if let Some(had) = gone.iter().position(|one| one.id == stack_id) {
        // The bottom rotted: the first kept takes the stack's id.
        gone[had].id = kept[0].id;
        kept[0].id = stack_id;
    }
    let mut kept = kept.into_iter();
    *item = kept.next().expect("not all rotten");
    item.above = kept.collect();
    let mut gone = gone.into_iter();
    let mut off = gone.next().expect("one rotten");
    off.above = gone.collect();
    spoil(&mut off);
    (true, Some(off))
}

impl Inventory {
    /// Puts what rotted off carried stacks into free room in the grid each
    /// lay in: what has no room is given back, for the server to drop at
    /// its player's feet.
    pub(super) fn place_rotted(&mut self, rotted: Vec<Rotted>) -> Vec<Rotted> {
        let mut left = Vec::new();
        for one in rotted {
            let holder = one.inside.map_or(Holder::Inventory, Holder::Inside);
            let Some((x, y, rotation)) =
                self.first_place_for_new(&one.item, holder, Rotation::None)
            else {
                left.push(one);
                continue;
            };
            let grid = self.grid_mut(holder).expect("it has room");
            grid.push(Placed {
                item: one.item,
                x,
                y,
                rotation,
            });
        }
        left
    }
}
