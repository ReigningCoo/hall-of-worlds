//! `Agent`: what goes into the Vat with a hide, which item is which, how many
//! grams of it an item gives, and how much a kilogram of hide needs.

use serde::{Deserialize, Serialize};

use crate::butchery::Piece;
use crate::item::{Item, ItemKind};
use crate::potion::Liquid;

/// What a bottle of oil gives, in grams: its 100 ml.
pub const OIL_GRAMS: u32 = 100;

/// The brain's key among organs (`livestock::Parts`).
const BRAIN: &str = "brain";

/// Something that goes into the Vat with a hide.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Agent {
    Tanbark,
    Alum,
    Salt,
    Flour,
    Egg,
    /// An animal's brain (`butchery::Piece::Organ("brain")`).
    Brain,
    /// A bottle of any oil, or an animal's fat (`butchery::Piece::Fat`).
    Oil,
    /// Ash from a fire, for liming (no lime yet).
    Ash,
}

impl Agent {
    pub const ALL: [Self; 8] = [
        Self::Tanbark,
        Self::Alum,
        Self::Salt,
        Self::Flour,
        Self::Egg,
        Self::Brain,
        Self::Oil,
        Self::Ash,
    ];

    /// What this item is as something going in with a hide, if anything.
    pub fn of(item: &Item) -> Option<Self> {
        match item.kind {
            ItemKind::Tanbark => Some(Self::Tanbark),
            ItemKind::Alum => Some(Self::Alum),
            ItemKind::Salt => Some(Self::Salt),
            ItemKind::Flour => Some(Self::Flour),
            ItemKind::Egg => Some(Self::Egg),
            ItemKind::Ash => Some(Self::Ash),
            ItemKind::Bottle => match &item.bottle()?.liquid {
                Some(Liquid::Oil(_)) => Some(Self::Oil),
                _ => None,
            },
            ItemKind::AnimalPart => match &item.butchered()?.piece {
                Piece::Organ(key) if key == BRAIN => Some(Self::Brain),
                Piece::Fat(_) => Some(Self::Oil),
                _ => None,
            },
            _ => None,
        }
    }

    /// Grams of it a kilogram of hide needs (Claude's first guesses): bark
    /// half its weight, a little alum and salt, flour, an egg, a brain's
    /// worth, oil or fat, ash for liming.
    pub const fn per_kg(self) -> u32 {
        match self {
            Self::Tanbark => 500,
            Self::Alum | Self::Salt | Self::Oil => 50,
            Self::Flour | Self::Ash => 100,
            Self::Egg => 55,
            Self::Brain => 15,
        }
    }

    /// Grams of it a hide of `hide_grams` needs, at least 1.
    pub fn needed(self, hide_grams: u32) -> u32 {
        (u64::from(hide_grams) * u64::from(self.per_kg()))
            .div_ceil(1000)
            .max(1) as u32
    }
}

/// How many grams one of `item` gives: a bottle's oil, anything else its
/// weight. All of a stack is `grams_in` × its count.
pub fn grams_each(item: &Item) -> u32 {
    match item.kind {
        ItemKind::Bottle => OIL_GRAMS,
        _ => item.own_weight().max(1),
    }
}

/// How many grams all of `item` gives.
pub fn grams_in(item: &Item) -> u32 {
    grams_each(item).saturating_mul(item.count)
}
