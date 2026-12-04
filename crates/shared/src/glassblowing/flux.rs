//! The flux a melt's sand is fused with (owner): it sets the glass. Wood Ash
//! gives green forest glass, Soda clear glass, a Lead ingot crystal. How
//! much each Sand takes is Claude's first guess.

use crate::glass::GlassColour;
use crate::item::{Item, ItemKind};
use crate::material::Material;
use crate::stock::Stock;

/// Ash pieces (20 g each) for each Sand: half a kilogram of wood ash.
pub const ASH_PER_SAND: u32 = 25;
/// Soda lumps (500 g each) for each Sand.
pub const SODA_PER_SAND: u32 = 1;
/// Grams of a Lead ingot for each Sand.
pub const LEAD_PER_SAND: u32 = 500;

/// A melt's flux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flux {
    /// Wood ash (`ItemKind::Ash`): potash forest glass, its own lime in it.
    Ash,
    /// Soda (natron or soda ash): clear soda-lime glass, wanting Lime.
    Soda,
    /// Lead from an ingot: heavy, bright lead crystal.
    Lead,
}

impl Flux {
    /// The flux an item is: Ash, Soda, or a Lead ingot.
    pub fn of(item: &Item) -> Option<Self> {
        match item.kind {
            ItemKind::Ash => Some(Self::Ash),
            ItemKind::Soda => Some(Self::Soda),
            _ => item
                .stock()
                .filter(|stock| stock.stock == Stock::Ingot && stock.material == Material::Lead)
                .map(|_| Self::Lead),
        }
    }

    /// The glass it makes with no colourant.
    pub fn colour(self) -> GlassColour {
        match self {
            Self::Ash => GlassColour::Green,
            Self::Soda => GlassColour::Clear,
            Self::Lead => GlassColour::Crystal,
        }
    }

    /// How much of it `sand` Sand takes: pieces of Ash or Soda, grams of Lead.
    pub fn needed(self, sand: u32) -> u32 {
        sand * match self {
            Self::Ash => ASH_PER_SAND,
            Self::Soda => SODA_PER_SAND,
            Self::Lead => LEAD_PER_SAND,
        }
    }

    /// Whether it wants Lime to stabilise it (soda glass weeps without).
    pub fn wants_lime(self) -> bool {
        self == Self::Soda
    }

    /// How much an item holds of it: a count, or a Lead ingot's grams.
    pub fn amount(self, item: &Item) -> u32 {
        match self {
            Self::Lead => item.stock().map_or(0, |stock| stock.grams),
            _ => item.count,
        }
    }

    /// What `amount` of it weighs, in grams.
    pub fn grams(self, amount: u32) -> u32 {
        match self {
            Self::Ash => amount * crate::campfire::ASH_GRAMS,
            Self::Soda => amount * crate::glass::SODA_GRAMS,
            Self::Lead => amount,
        }
    }
}
