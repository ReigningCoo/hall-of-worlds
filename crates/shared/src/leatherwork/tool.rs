//! The four tools of a Leatherworker's Bench, each with its own sub-skill
//! under Leatherwork (leatherwork plan, owner 2026-12-01): the Round Knife
//! cuts the pieces (Clicking), the Awl sews and rivets them (Stitching),
//! the Last shapes them (Moulding) and the Stamps finish them (Tooling).

use serde::{Deserialize, Serialize};

use crate::item::{Item, ItemKind};

/// Leatherwork itself: the chance and the step limit lean on it.
pub const LEATHERWORK: &str = crate::tanning::LEATHERWORK;
/// Clicking: the Round Knife's (cutting out the pieces).
pub const CLICKING: &str = "crafting/leatherwork/clicking";
/// Stitching: the Awl's (sewing, lacing and riveting).
pub const STITCHING: &str = "crafting/leatherwork/stitching";
/// Moulding: the Last's (shaping wet leather, hardening it in hot water).
pub const MOULDING: &str = "crafting/leatherwork/moulding";
/// Tooling: the Stamps' (decoration, dye and finish).
pub const TOOLING: &str = "crafting/leatherwork/tooling";

/// One leatherwork tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tool {
    RoundKnife,
    Awl,
    Last,
    Stamps,
    // New tools go at the end: messages carry one by its place in this list.
}

impl Tool {
    pub const ALL: [Tool; 4] = [Self::RoundKnife, Self::Awl, Self::Last, Self::Stamps];

    /// "Round Knife", "Awl", "Last", "Stamps".
    pub fn name(self) -> &'static str {
        match self {
            Self::RoundKnife => "Round Knife",
            Self::Awl => "Awl",
            Self::Last => "Last",
            Self::Stamps => "Stamps",
        }
    }

    /// Its sub-skill's path in the skill tree, under Leatherwork.
    pub fn sub_skill(self) -> &'static str {
        match self {
            Self::RoundKnife => CLICKING,
            Self::Awl => STITCHING,
            Self::Last => MOULDING,
            Self::Stamps => TOOLING,
        }
    }

    /// The kind of item it is: each is an item of its own.
    pub fn item(self) -> ItemKind {
        match self {
            Self::RoundKnife => ItemKind::RoundKnife,
            Self::Awl => ItemKind::Awl,
            Self::Last => ItemKind::Last,
            Self::Stamps => ItemKind::Stamps,
        }
    }

    /// The tool an item is, if any.
    pub fn of_item(item: &Item) -> Option<Tool> {
        Self::ALL.into_iter().find(|tool| tool.item() == item.kind)
    }

    /// Its place in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }
}
