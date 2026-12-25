//! What trading with its owner does to a hireling's morale: gifts raise it by
//! their worth against its wage, small ones adding up towards the next point
//! (owner), and what it is asked for lowers it (`morale_rules`).

use super::morale_rules::{TAKING_FLOOR, gear_taken_fall, gift_raise};
use super::{Companion, Morale};

impl Companion {
    /// Its morale after a trade with its owner, and what of its gifts is
    /// left over towards the next point (`gift_raise`): raised by what it is
    /// given, worth `given` copper (up to the gift cap, `Morale::gift`), then
    /// lowered by what it is asked for, worth `taken` (`gear_taken_fall`).
    fn after_trade(&self, given: u64, taken: u64) -> (Morale, u64) {
        let wage = self.gift_wage();
        let (raise, left) = gift_raise(self.gifts_left, given, wage);
        let mut after = self.morale;
        after.gift(raise);
        after.fall(gear_taken_fall(taken, wage));
        (after, left)
    }

    /// Whether it lets its owner take things worth `taken` copper while
    /// giving it things worth `given`: nothing taken, or its morale left at
    /// `TAKING_FLOOR` or more.
    pub fn may_take(&self, given: u64, taken: u64) -> bool {
        taken == 0 || self.after_trade(given, taken).0.value() >= TAKING_FLOOR
    }

    /// It was given things worth `given` copper and asked for things worth
    /// `taken`: its morale moves by both, what is left over of the gifts kept
    /// towards the next.
    pub fn traded(&mut self, given: u64, taken: u64) {
        (self.morale, self.gifts_left) = self.after_trade(given, taken);
    }
}
