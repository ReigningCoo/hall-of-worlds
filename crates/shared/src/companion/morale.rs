//! A companion's morale: 0 to 100, feeding a hireling's courage; at 0 it leaves.

use serde::{Deserialize, Serialize};

/// The most morale there is: deeds raise it here.
pub const MORALE_MOST: u8 = 100;

/// The most gifts (coins or gear) raise morale to (Claude's guess).
pub const GIFT_CAP: u8 = 75;

/// A new hireling's morale (Claude's guess).
pub const HIRED_MORALE: u8 = 60;

/// Morale, 0 to `MORALE_MOST`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Morale(u8);

impl Default for Morale {
    fn default() -> Self {
        Self(HIRED_MORALE)
    }
}

impl Morale {
    /// Morale at this much, at most `MORALE_MOST`.
    pub fn new(value: u8) -> Self {
        Self(value.min(MORALE_MOST))
    }

    /// As much as it is.
    pub fn value(self) -> u8 {
        self.0
    }

    /// Whether it has run out: the companion leaves.
    pub fn is_gone(self) -> bool {
        self.0 == 0
    }

    /// Lowered by a missed wage, being left hurt or being knocked out.
    pub fn fall(&mut self, by: u8) {
        self.0 = self.0.saturating_sub(by);
    }

    /// Lowered by taking gear back, never below 1 from this: it doesn't walk
    /// out at once, though the next fall may see it go.
    pub fn fall_keeping_one(&mut self, by: u8) {
        if self.0 > 1 {
            self.0 = self.0.saturating_sub(by).max(1);
        }
    }

    /// Raised by a gift, up to `GIFT_CAP`; never lowered if already above.
    pub fn gift(&mut self, by: u8) {
        if self.0 < GIFT_CAP {
            self.0 = self.0.saturating_add(by).min(GIFT_CAP);
        }
    }

    /// Moved `by` back towards a new hireling's (`HIRED_MORALE`), never past
    /// it: resting paid at The Way Inn (companions' home plan PR 3).
    pub fn drift(&mut self, by: u8) {
        self.0 = match self.0 < HIRED_MORALE {
            true => self.0.saturating_add(by).min(HIRED_MORALE),
            false => self.0.saturating_sub(by).max(HIRED_MORALE),
        };
    }

    /// Raised to the top by a deed done together (a battle won, a boss
    /// killed, a puzzle solved, a quest handed in).
    pub fn deed(&mut self) {
        self.0 = MORALE_MOST;
    }
}
