//! Wearing an item down (durability plan PR 3): its condition lowered, never
//! its ceiling (repair brings it back), and what mobs drop rolled a little
//! worn.

use super::{Condition, FULL, wears};
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::rng::Rng;

/// The least condition a mob's dropped gear has (owner): 90%.
pub const LOOT_LEAST: u16 = 9_000;

impl Item {
    /// Worn down by `amount` hundredths of a percent, to 0 at the least
    /// (broken). Whether it changed.
    pub fn wear_down(&mut self, amount: u16) -> bool {
        let now = self.condition.now.saturating_sub(amount);
        let changed = now != self.condition.now;
        self.condition = Condition::new(now, self.condition.ceiling);
        changed
    }

    /// A mob's drop (owner): if it can wear, rolled from `rng` to between
    /// `LOOT_LEAST` and perfect, its ceiling left whole.
    pub fn as_loot(&mut self, rng: &mut Rng) {
        if wears(self.kind).is_some() {
            let now = rng.range_u64(u64::from(LOOT_LEAST), u64::from(FULL) + 1) as u16;
            let now = now.min(self.condition.now);
            self.condition = Condition::new(now, self.condition.ceiling);
        }
    }
}

impl Inventory {
    /// Wears the carried item with this id, on a stack or not, down by
    /// `amount`. Whether it changed (it is carried, and wasn't already
    /// broken).
    pub fn wear_down(&mut self, id: Id, amount: u16) -> bool {
        amount > 0 && (self.find_stacked_mut(id)).is_some_and(|item| item.wear_down(amount))
    }
}
