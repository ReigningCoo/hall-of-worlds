//! The five glassblowing tools, each with its own sub-skill (glass and
//! pottery plan, owner 2026-12-01). Four are items, carried or put on a
//! Glass Furnace (`crafting_bench::GLASS_FURNACE_TOOLS`); the lehr is the
//! furnace's own, as a hearth's Oven, not an item.

use serde::{Deserialize, Serialize};

use super::skills::{ANNEALING, BLOWING, FINISHING, MELTING, SHAPING};
use crate::item::{Item, ItemKind};

/// One glassblowing tool, in the order a blowing's steps go (`Blowing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tool {
    /// The Glass Pot: the batch melted into glass (`Melt`).
    GlassPot,
    /// The Blowing Iron: a gather blown free or into a mould. Not called a
    /// Blowpipe: that is Jewellery's soldering tool.
    BlowingIron,
    /// The Jacks: the bubble necked, opened and shaped.
    Jacks,
    /// The Pontil: the piece moved onto it for its rim, handle, foot or arms.
    Pontil,
    /// The Glass Furnace's own lehr: cooling slowly so it doesn't crack.
    Lehr,
    // New tools go at the end: messages carry one by its place in this list.
}

impl Tool {
    pub const ALL: [Self; 5] = [
        Self::GlassPot,
        Self::BlowingIron,
        Self::Jacks,
        Self::Pontil,
        Self::Lehr,
    ];

    /// "Glass Pot", "Blowing Iron", "Jacks", "Pontil", "Lehr".
    pub fn name(self) -> &'static str {
        match self {
            Self::GlassPot => "Glass Pot",
            Self::BlowingIron => "Blowing Iron",
            Self::Jacks => "Jacks",
            Self::Pontil => "Pontil",
            Self::Lehr => "Lehr",
        }
    }

    /// Its sub-skill's path in the skill tree, under Glassblowing.
    pub fn sub_skill(self) -> &'static str {
        match self {
            Self::GlassPot => MELTING,
            Self::BlowingIron => BLOWING,
            Self::Jacks => SHAPING,
            Self::Pontil => FINISHING,
            Self::Lehr => ANNEALING,
        }
    }

    /// The kind of item it is, or `None` for the lehr, a Glass Furnace's own.
    pub fn item(self) -> Option<ItemKind> {
        match self {
            Self::GlassPot => Some(ItemKind::GlassPot),
            Self::BlowingIron => Some(ItemKind::BlowingIron),
            Self::Jacks => Some(ItemKind::Jacks),
            Self::Pontil => Some(ItemKind::Pontil),
            Self::Lehr => None,
        }
    }

    /// The tool an item is, if any.
    pub fn of_item(item: &Item) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|tool| tool.item() == Some(item.kind))
    }

    /// Its place in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }
}
