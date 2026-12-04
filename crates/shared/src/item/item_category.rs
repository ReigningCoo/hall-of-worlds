//! `ItemCategory`: the broad sorts of item, for filtering and sorting grids;
//! which each kind is in is `category.rs`.

use serde::{Deserialize, Serialize};

/// A broad sort of item. Every kind is in exactly one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ItemCategory {
    Weapons,
    Armour,
    Clothing,
    Jewellery,
    Containers,
    Food,
    Valuables,
    Materials,
    Other,
}

impl ItemCategory {
    /// Every category, in the order they are listed.
    pub const ALL: [Self; 9] = [
        Self::Weapons,
        Self::Armour,
        Self::Clothing,
        Self::Jewellery,
        Self::Containers,
        Self::Food,
        Self::Valuables,
        Self::Materials,
        Self::Other,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Weapons => "Weapons",
            Self::Armour => "Armour",
            Self::Clothing => "Clothing",
            Self::Jewellery => "Jewellery",
            Self::Containers => "Containers",
            Self::Food => "Food",
            Self::Valuables => "Valuables",
            Self::Materials => "Materials",
            Self::Other => "Other",
        }
    }
}
