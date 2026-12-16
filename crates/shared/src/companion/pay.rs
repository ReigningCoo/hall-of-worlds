//! What a hireling is paid: a daily wage and an optional share of coins.

use serde::{Deserialize, Serialize};

/// The largest share of coins a hireling may agree to, in percent (Claude's
/// guess).
pub const MOST_SHARE: u8 = 50;

/// A hireling's pay, agreed when hired. Items found stay the owner's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pay {
    /// Copper a world-time day, paid up front from carried coins when hired
    /// and each day after; half while kept at The Way Inn.
    pub wage: u32,
    /// Percent of the coins picked up while it is with its owner, at most
    /// `MOST_SHARE`.
    pub share: u8,
}

impl Pay {
    /// A wage and share, the share at most `MOST_SHARE`.
    pub fn new(wage: u32, share: u8) -> Self {
        Self {
            wage,
            share: share.min(MOST_SHARE),
        }
    }

    /// The wage a day while kept at The Way Inn: half, rounded up (a
    /// retainer; Claude's choice).
    pub fn retainer(self) -> u32 {
        self.wage.div_ceil(2)
    }

    /// The hireling's share of `coins` picked up, rounded down; the rest is
    /// the owner's.
    pub fn share_of(self, coins: u64) -> u64 {
        coins * u64::from(self.share.min(MOST_SHARE)) / 100
    }
}
