//! `Condition`: how good an item is now, and the most repair can bring it
//! back to, in hundredths of a percent.

use serde::{Deserialize, Serialize};

/// Perfect: 100%, in hundredths of a percent.
pub const FULL: u16 = 10_000;

/// An item's condition (owner): `now` is what it is, `ceiling` the most
/// repair can bring it back to. Both in hundredths of a percent, 0 to
/// `FULL`, with `now` never above `ceiling`. Wear lowers only `now`; decay
/// lowers both. At 0 a wearable item is broken, but repairable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Condition {
    pub now: u16,
    pub ceiling: u16,
}

impl Default for Condition {
    /// Perfect, as every item made before durability loads.
    fn default() -> Self {
        Self::PERFECT
    }
}

impl Condition {
    pub const PERFECT: Self = Self {
        now: FULL,
        ceiling: FULL,
    };

    /// A condition of `now` under `ceiling`, each kept to 0 to `FULL` and `now`
    /// to the ceiling.
    pub fn new(now: u16, ceiling: u16) -> Self {
        let ceiling = ceiling.min(FULL);
        Self {
            now: now.min(ceiling),
            ceiling,
        }
    }

    /// Whether it is as good as new: nothing to show.
    pub fn is_perfect(self) -> bool {
        self == Self::PERFECT
    }

    /// Whether it is broken: at 0%.
    pub fn is_broken(self) -> bool {
        self.now == 0
    }

    /// How well it works now (`effectiveness`), in hundredths of a percent.
    pub fn effectiveness(self) -> u16 {
        super::effectiveness(self.now)
    }

    /// Two counted stacks joined (owner): each of now and ceiling the average
    /// weighted by count, rounded down.
    pub fn joined(self, count: u32, other: Self, other_count: u32) -> Self {
        let total = (count as u64 + other_count as u64).max(1);
        let mean = |a: u16, b: u16| {
            ((a as u64 * count as u64 + b as u64 * other_count as u64) / total) as u16
        };
        Self::new(mean(self.now, other.now), mean(self.ceiling, other.ceiling))
    }

    /// Two pieces of stock joined: the average weighted by their grams.
    pub fn joined_by_grams(self, grams: u32, other: Self, other_grams: u32) -> Self {
        self.joined(grams, other, other_grams)
    }
}
