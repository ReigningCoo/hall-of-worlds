//! Tailoring's six tools, each with its own sub-skill under Tailoring
//! (tailoring plan, owner 2026-12-01): the Cards card or comb fibre
//! (Carding), the Spindle spins and plies it (Spinning), the Band Loom
//! weaves narrow cloth (Weaving), the Vat dyes, fulls and felts (Dyeing),
//! the Shears cut out (Cutting Out) and the Needle sews (Sewing).

use serde::{Deserialize, Serialize};

use crate::fibre::{Ease, Fibre};
use crate::item::{Item, ItemKind};

/// Tailoring itself: the chance and the step limit lean on it.
pub const TAILORING: &str = "crafting/tailoring";
/// Carding: the Cards' (carding or combing fibre).
pub const CARDING: &str = "crafting/tailoring/carding";
/// Spinning: the Spindle's (spinning and plying thread).
pub const SPINNING: &str = "crafting/tailoring/spinning";
/// Weaving: the Band Loom's (and PR 4's Loom's).
pub const WEAVING: &str = "crafting/tailoring/weaving";
/// Dyeing: the Vat's (dye baths, fulling, felt).
pub const DYEING: &str = "crafting/tailoring/dyeing";
/// Cutting Out: the Shears'.
pub const CUTTING_OUT: &str = "crafting/tailoring/cutting";
/// Sewing: the Needle's.
pub const SEWING: &str = "crafting/tailoring/sewing";

/// One tailoring tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tool {
    Cards,
    Spindle,
    BandLoom,
    Vat,
    Shears,
    Needle,
    // New tools go at the end: messages carry one by its place in this list.
}

impl Tool {
    pub const ALL: [Tool; 6] = [
        Self::Cards,
        Self::Spindle,
        Self::BandLoom,
        Self::Vat,
        Self::Shears,
        Self::Needle,
    ];

    /// "Cards", "Spindle", "Band Loom", "Vat", "Shears", "Needle".
    pub fn name(self) -> &'static str {
        match self {
            Self::Cards => "Cards",
            Self::Spindle => "Spindle",
            Self::BandLoom => "Band Loom",
            Self::Vat => "Vat",
            Self::Shears => "Shears",
            Self::Needle => "Needle",
        }
    }

    /// Its sub-skill's path in the skill tree, under Tailoring.
    pub fn sub_skill(self) -> &'static str {
        match self {
            Self::Cards => CARDING,
            Self::Spindle => SPINNING,
            Self::BandLoom => WEAVING,
            Self::Vat => DYEING,
            Self::Shears => CUTTING_OUT,
            Self::Needle => SEWING,
        }
    }

    /// The kind of item it is: each is an item of its own.
    pub fn item(self) -> ItemKind {
        match self {
            Self::Cards => ItemKind::Cards,
            Self::Spindle => ItemKind::Spindle,
            Self::BandLoom => ItemKind::BandLoom,
            Self::Vat => ItemKind::Vat,
            Self::Shears => ItemKind::Shears,
            Self::Needle => ItemKind::Needle,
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

    /// How readily a fibre takes this step (fibre plan PR 1's traits):
    /// carding and spinning by `spins`, weaving by `weaves`, the Vat by
    /// `dyes`; cutting out and sewing go as easily for any.
    pub fn ease(self, fibre: Fibre) -> Ease {
        match self {
            Self::Cards | Self::Spindle => fibre.spins(),
            Self::BandLoom => fibre.weaves(),
            Self::Vat => fibre.dyes(),
            Self::Shears | Self::Needle => Ease::Fair,
        }
    }
}
