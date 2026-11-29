//! `Taking`: what one taker gets of a part, by their Butchery and the part's
//! requirement (owner, 2026-11-28).

use serde::{Deserialize, Serialize};

use crate::item::Quality;

/// Up to this many points short of a part's requirement, it comes damaged
/// (Poor); further short, it can't be taken.
pub const POOR_WITHIN: u8 = 5;

/// What a taker would get of a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Taking {
    /// Taken at this quality.
    At(Quality),
    /// Beyond their skill: more than `POOR_WITHIN` short.
    Beyond,
}

impl Taking {
    /// What someone with this Butchery percent gets of a part asking
    /// `requirement`, its quality kept within `lowest` and `highest` (a
    /// damaged one is Poor all the same).
    pub fn of(butchery: u8, requirement: u8, (lowest, highest): (Quality, Quality)) -> Self {
        if butchery.saturating_add(POOR_WITHIN) < requirement {
            return Self::Beyond;
        }
        if butchery < requirement {
            return Self::At(Quality::Poor);
        }
        let quality = quality_by_margin(butchery - requirement);
        Self::At(quality.clamp(lowest, highest.max(lowest)))
    }

    /// The quality taken, unless it is beyond them.
    pub fn quality(self) -> Option<Quality> {
        match self {
            Self::At(quality) => Some(quality),
            Self::Beyond => None,
        }
    }
}

/// The quality a part comes in with this many Butchery points to spare over
/// its requirement: Common at none, Uncommon from 10, Rare from 25, Epic from
/// 45, Legendary from 70 (first guesses).
pub fn quality_by_margin(margin: u8) -> Quality {
    match margin {
        0..=9 => Quality::Common,
        10..=24 => Quality::Uncommon,
        25..=44 => Quality::Rare,
        45..=69 => Quality::Epic,
        _ => Quality::Legendary,
    }
}
