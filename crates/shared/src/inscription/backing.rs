//! What an inscription is in, as a whole: how long it lasts, how often it can
//! be used, and whether it can be empowered at all.

use serde::{Deserialize, Serialize};

use super::{Inlay, Life, Medium, Reading};
use crate::durability::toughness;
use crate::item::Quality;

/// Two real days in seconds: the life of a material of hardness 10, and what
/// one use of three runes costs.
pub(super) const TWO_DAYS: u64 = 2 * 24 * 60 * 60;

/// Stone only scratched lasts this many times less than cut.
const SCRATCHED: u64 = 20;

/// The material behind an inscription.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backing {
    pub medium: Medium,
    /// The thing's quality, `None` for the ground and walls: as Common.
    pub quality: Option<Quality>,
    inlay: Option<Inlay>,
}

impl Backing {
    pub fn new(medium: Medium, quality: Option<Quality>) -> Self {
        Self {
            medium,
            quality,
            inlay: None,
        }
    }

    /// The same with its runes filled with metal, `None` where they can't be.
    pub fn inlaid(self, inlay: Inlay) -> Option<Self> {
        self.medium.takes_inlay().then_some(Self {
            inlay: Some(inlay),
            ..self
        })
    }

    /// The metal in its runes. A saved or sent one its material can't hold
    /// counts for nothing.
    pub fn inlay(&self) -> Option<Inlay> {
        self.inlay.filter(|_| self.medium.takes_inlay())
    }

    /// How long runes in it last unused: 2 real days × (hardness ÷ 10)² ×
    /// toughness ÷ 100, times its inlay (Claude's numbers).
    pub fn life(&self) -> Life {
        let hardness = u64::from(self.medium.hardness_tenths());
        let toughness = u64::from(toughness(self.quality));
        let plain = TWO_DAYS * hardness * hardness * toughness / 1_000_000;
        let scratched = match self.medium {
            Medium::ScratchedStone => SCRATCHED,
            _ => 1,
        };
        Life::new(plain / scratched * self.inlay().map_or(1, Inlay::times))
    }

    /// Whether it holds as the runes are empowered, rather than breaking.
    /// Anything holds a single set, for one use at least. Repeats need a
    /// material with the life for a whole use (Claude).
    pub fn holds(&self, reading: &Reading) -> bool {
        reading.sets == 1 || self.life().seconds() >= reading.strain().seconds()
    }
}
