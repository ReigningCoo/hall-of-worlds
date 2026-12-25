//! What makes a boss harder than others of its kind (owner), whoever's boss it
//! is: more of every attribute, more again for each step of its tier, and more
//! Health. Clients draw its health bar in its rank's metal.

use serde::{Deserialize, Serialize};

use super::Spawn;
use crate::item::Quality;
use crate::sheet::{Attribute, Attributes};

/// What every boss has more of in each attribute than its kind (Claude's first
/// guess).
pub const BOSS_ATTRIBUTES: u16 = 4;
/// What each step of its tier above Common adds to that.
pub const TIER_ATTRIBUTES: u16 = 2;

/// How hard a boss is among bosses: the metal round its health bar. Harder
/// ones, in gold, come later (owner).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BossRank {
    Silver,
}

impl BossRank {
    /// How much Health it has, in percent of what its attributes give anyone
    /// (Claude's first guess).
    pub const fn health_percent(self) -> u32 {
        match self {
            Self::Silver => 150,
        }
    }

    /// A boss's most Health, from the most its attributes and gear give.
    pub fn most_health(self, most: u32) -> u32 {
        let raised = u64::from(most) * u64::from(self.health_percent()) / 100;
        u32::try_from(raised).unwrap_or(u32::MAX)
    }
}

/// A boss of `tier`'s attributes, from what one of its kind rolled.
pub fn boss_attributes(rolled: Attributes, tier: Quality) -> Attributes {
    let steps = (tier as u16).saturating_sub(Quality::Common as u16);
    let more = BOSS_ATTRIBUTES + TIER_ATTRIBUTES * steps;
    let mut raised = rolled;
    for which in Attribute::ALL {
        raised.set(which, rolled.get(which).saturating_add(more));
    }
    raised
}

impl Spawn {
    /// Makes it a boss of `rank` and `tier`.
    pub fn make_boss(&mut self, rank: BossRank, tier: Quality) {
        self.attributes = boss_attributes(self.attributes, tier);
        self.boss = Some(rank);
    }
}

#[cfg(test)]
mod tests;
