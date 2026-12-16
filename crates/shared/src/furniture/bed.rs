//! Beds (tavern furniture plan PR 7): a wooden bed, 2 long, its head against
//! a wall. The model is smaller than its cells (owner's), so there is room to
//! walk round it even in a corner. Nobody sleeps in one yet. A pet's basket
//! (companions plan PR 5) is a bed too, one cell: in a player's own room at
//! The Way Inn each bed keeps one hireling and each basket one pet.

use serde::{Deserialize, Serialize};

/// A bed's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Bed {
    /// 2 × 1.
    Single,
    /// 2 × 2.
    Double,
    /// A pet's bed, a basket: 1 × 1.
    Basket,
}

impl Bed {
    pub const ALL: [Self; 3] = [Self::Single, Self::Double, Self::Basket];
    /// The beds people sleep in, not a pet's basket.
    pub const PEOPLE: [Self; 2] = [Self::Single, Self::Double];

    /// Cells head to foot.
    pub fn length(self) -> u8 {
        match self {
            Self::Single | Self::Double => 2,
            Self::Basket => 1,
        }
    }

    /// Cells across.
    pub fn width(self) -> u8 {
        match self {
            Self::Single | Self::Basket => 1,
            Self::Double => 2,
        }
    }

    /// Whether it is a pet's (a basket), keeping a pet rather than a
    /// hireling.
    pub fn is_for_pets(self) -> bool {
        self == Self::Basket
    }
}
