//! Leatherwork's parts (leatherwork plan PR 4, owner 2026-12-01): straps,
//! which Smithing's plate is fitted with, and leather cords, round cords or
//! flat thongs, for Jewellery's necklaces. Cut with the Round Knife from
//! leather or rawhide stock; counted, stacking by their form and quality.

use serde::{Deserialize, Serialize};

use crate::item::{ItemKind, Shape};
use crate::material::Material;
use crate::rng::Rng;

/// One strap's grams: about 60 cm by 2.5 cm of harness leather (Claude's
/// first guess).
pub const STRAP_GRAMS: u32 = 30;
/// One cord's or thong's grams: a metre of 3 mm cord (Claude's first guess).
pub const CORD_GRAMS: u32 = 8;

/// What a lace is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Lace {
    /// A strap: `ItemKind::Strap`.
    Strap,
    /// A round cord, rolled from a thin strip: `ItemKind::LeatherCord`.
    Cord,
    /// A flat thong: `ItemKind::LeatherCord`.
    Thong,
}

/// A strap's or cord's form: which and of what leather.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LaceForm {
    pub lace: Lace,
    pub leather: Material,
}

/// The leathers laces are cut from: any tannage of hide stock but fur, and
/// parchment, which tears.
pub const LACE_LEATHERS: [Material; 4] = [
    Material::Leather,
    Material::Suede,
    Material::Rawhide,
    Material::BuffLeather,
];

impl Lace {
    /// The laces of a kind: a strap, or a cord or thong.
    pub fn of_kind(kind: ItemKind) -> &'static [Lace] {
        match kind {
            ItemKind::Strap => &[Self::Strap],
            ItemKind::LeatherCord => &[Self::Cord, Self::Thong],
            _ => &[],
        }
    }

    /// "Strap", "Cord", "Thong".
    pub fn name(self) -> &'static str {
        match self {
            Self::Strap => "Strap",
            Self::Cord => "Cord",
            Self::Thong => "Thong",
        }
    }

    /// One's grams.
    pub fn grams(self) -> u32 {
        match self {
            Self::Strap => STRAP_GRAMS,
            Self::Cord | Self::Thong => CORD_GRAMS,
        }
    }
}

impl LaceForm {
    /// "Rawhide Thong", "Leather Strap", "Suede Cord".
    pub fn name(&self) -> String {
        format!("{} {}", self.leather.name(), self.lace.name())
    }

    pub fn shape(&self) -> Shape {
        Shape::rectangle(1, 1)
    }

    pub fn grams(&self) -> u32 {
        self.lace.grams()
    }
}

/// A new lace of `kind` of the leather asked for (one of `LACE_LEATHERS`),
/// or rolled; `None` for another kind or leather.
pub fn roll_lace(rng: &mut Rng, kind: ItemKind, leather: Option<Material>) -> Option<LaceForm> {
    let laces = Lace::of_kind(kind);
    if laces.is_empty() {
        return None;
    }
    let leather = match leather {
        Some(leather) if LACE_LEATHERS.contains(&leather) => leather,
        Some(_) => return None,
        None => LACE_LEATHERS[rng.range_u64(0, LACE_LEATHERS.len() as u64) as usize],
    };
    let lace = laces[rng.range_u64(0, laces.len() as u64) as usize];
    Some(LaceForm { lace, leather })
}
