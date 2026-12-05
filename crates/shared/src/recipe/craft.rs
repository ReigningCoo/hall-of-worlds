//! `Craft`: which craft a recipe is for.

use serde::{Deserialize, Serialize};

/// The craft a recipe is for: Cooking now, Alchemy later (its scrolls' art
/// and emblem to tell them apart); Woodwork's drafts, its Plans (woodwork
/// plan PR 4); Smithing's, its Patterns (smithing plan PR 4); Leatherwork's,
/// its Templates (leatherwork plan PR 4); Tailoring's, its Designs (tailoring
/// plan PR 6); Jewellery's, its Designs too (jewellery plan PR 4). New crafts
/// go at the end: saves
/// carry one by its place.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum Craft {
    #[default]
    Cooking,
    Alchemy,
    Woodwork,
    Smithing,
    /// Leatherwork's Templates (leatherwork plan PR 4).
    Leatherwork,
    /// Tailoring's Designs (tailoring plan PR 6).
    Tailoring,
    /// Jewellery's Designs (jewellery plan PR 4).
    Jewellery,
    /// Glassblowing's Forms (glass and pottery plan PR 5).
    Glassblowing,
    /// Pottery's Forms (glass and pottery plan PR 5).
    Pottery,
}

impl Craft {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cooking => "Cooking",
            Self::Alchemy => "Alchemy",
            Self::Woodwork => "Woodwork",
            Self::Smithing => "Smithing",
            Self::Leatherwork => "Leatherwork",
            Self::Tailoring => "Tailoring",
            Self::Jewellery => "Jewellery",
            Self::Glassblowing => "Glassblowing",
            Self::Pottery => "Pottery",
        }
    }

    /// Whether drafts may be written for it (`Own::Draft`, crafting
    /// foundations PR 3): every item craft, not Cooking or Alchemy, which
    /// keep recipes and formulas instead.
    pub const fn takes_drafts(self) -> bool {
        !matches!(self, Self::Cooking | Self::Alchemy)
    }
}
