//! Glazes on fired clay (owner): lead (amber, or green with Copper Oxide),
//! tin (white), ash (the Ash item), salt (the Salt item, thrown into the
//! kiln, so no Glaze Mop) and celadon, on stoneware or porcelain only; salt
//! too, as it needs a stoneware kiln's heat. How much each takes for a pot
//! of a weight.

use serde::{Deserialize, Serialize};

use crate::alchemy::SALT_GRAMS;
use crate::campfire::ASH_GRAMS;
use crate::clay::Glaze;
use crate::glass::Colourant;
use crate::item::{Item, ItemKind};
use crate::material::Material;

/// One glaze as fired.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Glazing {
    /// Lead glaze: amber, or green with a Copper Oxide.
    Lead { green: bool },
    /// Tin glaze: opaque white.
    Tin,
    /// Ash glaze: wood ash run into a glaze, speckled and runny.
    Ash,
    /// Salt glaze: salt thrown into the hot kiln, orange-peel brown.
    Salt,
    /// Celadon: grey-green, on stoneware or porcelain only.
    Celadon,
}

/// Grams of glaze (a pot's, or ash) for each kilogram of fired ware.
pub const GLAZE_PER_KG: u32 = 250;
/// Grams of salt thrown in for each kilogram of fired ware.
pub const SALT_PER_KG: u32 = 50;

impl Glazing {
    /// The glazing from what is in the glaze's box and the colourant's:
    /// `None` for anything else, or a colourant other than a Copper Oxide on
    /// a lead glaze.
    pub fn of(glaze: &Item, colourant: Option<&Item>) -> Option<Self> {
        let copper = match colourant {
            None => false,
            Some(item) => match item.colourant() {
                Some(form) if form.colourant == Colourant::CopperOxide => true,
                _ => return None,
            },
        };
        let glazing = match (glaze.kind, glaze.glaze().map(|form| form.glaze)) {
            (ItemKind::Glaze, Some(Glaze::Lead)) => Self::Lead { green: copper },
            (ItemKind::Glaze, Some(Glaze::Tin)) => Self::Tin,
            (ItemKind::Glaze, Some(Glaze::Celadon)) => Self::Celadon,
            (ItemKind::Ash, _) => Self::Ash,
            (ItemKind::Salt, _) => Self::Salt,
            _ => return None,
        };
        match copper && !matches!(glazing, Self::Lead { .. }) {
            true => None,
            false => Some(glazing),
        }
    }

    /// "Amber Lead Glaze", "Green Lead Glaze", "Tin Glaze", "Ash Glaze",
    /// "Salt Glaze", "Celadon".
    pub fn name(self) -> &'static str {
        match self {
            Self::Lead { green: false } => "Amber Lead Glaze",
            Self::Lead { green: true } => "Green Lead Glaze",
            Self::Tin => "Tin Glaze",
            Self::Ash => "Ash Glaze",
            Self::Salt => "Salt Glaze",
            Self::Celadon => "Celadon",
        }
    }

    /// Whether it fires on a body: celadon and salt need stoneware's heat
    /// (stoneware or porcelain).
    pub fn suits(self, body: Material) -> bool {
        match self {
            Self::Celadon => Glaze::Celadon.suits(body),
            Self::Salt => matches!(body, Material::Stoneware | Material::Porcelain),
            _ => true,
        }
    }

    /// Whether it is laid on with the Glaze Mop: all but salt, thrown into
    /// the kiln.
    pub fn mopped(self) -> bool {
        self != Self::Salt
    }

    /// Quality steps it gives the ware (Claude's first guesses): ash runs, a
    /// step down; celadon, a step up.
    pub fn steps(self) -> i32 {
        match self {
            Self::Ash => -1,
            Self::Celadon => 1,
            _ => 0,
        }
    }

    /// Items it takes for a fired pot of `grams`: pots of glaze, pieces of
    /// Ash or Salt, at least one.
    pub fn needed(self, grams: u32) -> u32 {
        let (per_kg, each) = match self {
            Self::Ash => (GLAZE_PER_KG, ASH_GRAMS),
            Self::Salt => (SALT_PER_KG, SALT_GRAMS),
            // Every pot of glaze weighs the same (`Glaze::grams`).
            _ => (GLAZE_PER_KG, Glaze::Lead.grams()),
        };
        let wanted = u64::from(grams) * u64::from(per_kg) / 1000;
        (wanted.div_ceil(u64::from(each)) as u32).max(1)
    }

    /// Copper Oxides it takes: one for a green lead glaze.
    pub fn colourant(self) -> u32 {
        u32::from(self == Self::Lead { green: true })
    }
}
