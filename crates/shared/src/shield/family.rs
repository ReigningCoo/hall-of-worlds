//! `Family`: the four kinds of shield, one for each Defence leaf.

use serde::{Deserialize, Serialize};

use crate::skill::SkillId;

/// Which of the four Defence leaves a shield trains and defends by (owner,
/// 2026-12-01: keep the four). Ovals, adargas and crescents are Round shields,
/// Hungarian ones Kite shields, long narrow ones and pavises Tower shields.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Family {
    /// Small fist shields and parrying shields, held at arm's length.
    Buckler,
    /// Round shields and others about as long as wide.
    Round,
    /// Kite, heater and other shields pointed at the bottom.
    Kite,
    /// Body shields: long, curved or standing ones.
    Tower,
}

impl Family {
    pub const ALL: [Self; 4] = [Self::Buckler, Self::Round, Self::Kite, Self::Tower];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Buckler => "Buckler",
            Self::Round => "Round Shield",
            Self::Kite => "Kite Shield",
            Self::Tower => "Tower Shield",
        }
    }

    /// Its Defence leaf's key in the skill tree (`skill/branches/defence.rs`).
    pub const fn leaf_key(self) -> &'static str {
        match self {
            Self::Buckler => "buckler",
            Self::Round => "roundshield",
            Self::Kite => "kiteshield",
            Self::Tower => "towershield",
        }
    }

    /// Its Defence leaf.
    pub fn skill(self) -> Option<SkillId> {
        SkillId::find(&format!("combat/melee/defence/{}", self.leaf_key()))
    }
}
