//! Locked items (companions' home plan PR 2, owner 2026-12-17): a player
//! locks or unlocks their own from the menu of choices. Locked, a player's
//! own can't be traded (`trade`), and a companion never swaps one it wears
//! out for something better by itself. A whole stack locks together, so a
//! locked stack never joins an unlocked one (`looks_like` compares it).

use crate::id::Id;
use crate::item::{Inventory, Item};

impl Item {
    /// Whether it, or anything in it or stacked on it, is locked.
    pub fn holds_locked(&self) -> bool {
        self.locked
            || (self.contents.iter()).any(|placed| placed.item.holds_locked())
            || self.above.iter().any(Item::holds_locked)
    }

    /// Locks or unlocks it and everything stacked on it.
    pub fn set_locked(&mut self, locked: bool) {
        self.locked = locked;
        for one in &mut self.above {
            one.locked = locked;
        }
    }
}

impl Inventory {
    /// Locks or unlocks carried, worn or binned `id` with its stack: whether
    /// it is here and changed.
    pub fn set_locked(&mut self, id: Id, locked: bool) -> bool {
        match self.find_mut(id) {
            Some(item)
                if item.locked != locked || item.above.iter().any(|one| one.locked != locked) =>
            {
                item.set_locked(locked);
                true
            }
            _ => false,
        }
    }
}
