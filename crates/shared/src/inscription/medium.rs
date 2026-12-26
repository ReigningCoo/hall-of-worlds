//! What runes are written in: they must be *in* a material (owner), which
//! each use tears apart and time wears.

use serde::{Deserialize, Serialize};

use crate::durability::{SOFT, hardness};
use crate::material::{Category, Material};

/// What an inscription is written in, and how for stone. Hardest wearing last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Medium {
    Dirt,
    /// Parchment too, the game's own paper.
    Paper,
    Wood,
    /// Stone only scratched, not cut.
    ScratchedStone,
    CutStone,
    Metal(Material),
}

/// A bare rock's hardness, as `durability` has minerals'.
const STONE: u16 = 60;

impl Medium {
    /// What writing in something made of `material` is, `None` if runes can't
    /// be written in it. Stone and dirt are no `Material`s: they are the
    /// ground and walls.
    pub fn of(material: Material) -> Option<Self> {
        match material.category() {
            _ if material == Material::Parchment => Some(Self::Paper),
            Category::Wood => Some(Self::Wood),
            Category::Metal => Some(Self::Metal(material)),
            _ => None,
        }
    }

    /// How hard it is, in tenths of `durability::hardness` (steel 1000).
    pub fn hardness_tenths(self) -> u32 {
        let whole = match self {
            // Half of one: about 7 minutes' life.
            Self::Dirt => return 5,
            Self::Paper => SOFT,
            Self::Wood => hardness(Material::Wood),
            Self::ScratchedStone | Self::CutStone => STONE,
            Self::Metal(metal) => hardness(metal),
        };
        u32::from(whole) * 10
    }

    /// Whether its runes can be filled with metal: only grooves cut in stone
    /// or metal can (owner).
    pub fn takes_inlay(self) -> bool {
        matches!(self, Self::CutStone | Self::Metal(_))
    }
}

/// A metal filling the runes' grooves, worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Inlay {
    Iron,
    Copper,
    Silver,
    Gold,
}

impl Inlay {
    pub const ALL: [Self; 4] = [Self::Iron, Self::Copper, Self::Silver, Self::Gold];

    /// The inlay a metal makes, if it makes one.
    pub fn of(metal: Material) -> Option<Self> {
        Self::ALL.into_iter().find(|inlay| inlay.metal() == metal)
    }

    pub fn metal(self) -> Material {
        match self {
            Self::Iron => Material::Iron,
            Self::Copper => Material::Copper,
            Self::Silver => Material::Silver,
            Self::Gold => Material::Gold,
        }
    }

    /// How many times longer runes last, and so how many times more they
    /// can be used (owner's design, Claude's numbers).
    pub fn times(self) -> u64 {
        match self {
            Self::Iron => 10,
            Self::Copper => 20,
            Self::Silver => 50,
            Self::Gold => 100,
        }
    }
}
