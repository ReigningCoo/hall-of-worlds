//! The seven tools a woodwork process is built from, and the Woodwork
//! sub-skill each one has (woodwork plan, owner 2026-12-01).

use serde::{Deserialize, Serialize};

use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;
use crate::woodcutting::HeldAxe;

/// Woodwork itself: the chance and the step limit lean on it.
pub const WOODWORK: &str = "crafting/woodwork";
/// Sawing: the Saw's.
pub const SAWING: &str = "crafting/woodwork/sawing";
/// Hewing: the Axe's.
pub const HEWING: &str = "crafting/woodwork/hewing";
/// Riving: the Froe's.
pub const RIVING: &str = "crafting/woodwork/riving";
/// Shaving: the Drawknife's (planing and tillering too).
pub const SHAVING: &str = "crafting/woodwork/shaving";
/// Carving: the Chisel's (boring too).
pub const CARVING: &str = "crafting/woodwork/carving";
/// Turning: the Lathe's.
pub const TURNING: &str = "crafting/woodwork/turning";
/// Joinery: the Mallet's (assembling; at a fire also bending, hardening and
/// toasting).
pub const JOINERY: &str = "crafting/woodwork/joinery";

/// What blunt weapons' mallet is called (`blunt::table`'s hammers): the
/// Mallet tool.
pub const MALLET: &str = "Mallet";

/// One woodworking tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Tool {
    Saw,
    Axe,
    Froe,
    Drawknife,
    Chisel,
    Lathe,
    Mallet,
    // New tools go at the end: messages carry one by its place in this list.
}

impl Tool {
    pub const ALL: [Tool; 7] = [
        Self::Saw,
        Self::Axe,
        Self::Froe,
        Self::Drawknife,
        Self::Chisel,
        Self::Lathe,
        Self::Mallet,
    ];

    /// "Saw", "Axe", ...
    pub fn name(self) -> &'static str {
        match self {
            Self::Saw => "Saw",
            Self::Axe => "Axe",
            Self::Froe => "Froe",
            Self::Drawknife => "Drawknife",
            Self::Chisel => "Chisel",
            Self::Lathe => "Lathe",
            Self::Mallet => "Mallet",
        }
    }

    /// Its sub-skill's path in the skill tree, under Woodwork.
    pub fn sub_skill(self) -> &'static str {
        match self {
            Self::Saw => SAWING,
            Self::Axe => HEWING,
            Self::Froe => RIVING,
            Self::Drawknife => SHAVING,
            Self::Chisel => CARVING,
            Self::Lathe => TURNING,
            Self::Mallet => JOINERY,
        }
    }

    /// The kind of item it is, or `None` for the Lathe, a Workbench's own
    /// (owner's: only at a Workbench). The Axe is any one-handed axe and the
    /// Mallet blunt weapons' Mallet, so their kinds hold other things too:
    /// `of_item` tells.
    pub fn item(self) -> Option<ItemKind> {
        match self {
            Self::Saw => Some(ItemKind::Saw),
            Self::Axe => Some(ItemKind::Axe),
            Self::Froe => Some(ItemKind::Froe),
            Self::Drawknife => Some(ItemKind::Drawknife),
            Self::Chisel => Some(ItemKind::Chisel),
            Self::Lathe => None,
            Self::Mallet => Some(ItemKind::Hammer),
        }
    }

    /// The tool an item serves as: the Saw, Froe, Drawknife and Chisel are
    /// themselves, any one-handed axe is the Axe (`woodcutting::HeldAxe`, as
    /// Cooking's Knife is any knife) and blunt weapons' Mallet the Mallet.
    pub fn of_item(item: &Item) -> Option<Tool> {
        match item.kind {
            ItemKind::Saw => Some(Self::Saw),
            ItemKind::Froe => Some(Self::Froe),
            ItemKind::Drawknife => Some(Self::Drawknife),
            ItemKind::Chisel => Some(Self::Chisel),
            ItemKind::Axe => HeldAxe::of(item).map(|_| Self::Axe),
            ItemKind::Hammer => is_mallet(item).then_some(Self::Mallet),
            _ => None,
        }
    }

    /// Its place in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Whether `item` is blunt weapons' Mallet (`blunt::table`'s "Mallet" row).
pub fn is_mallet(item: &Item) -> bool {
    matches!(&item.form, Some(ItemForm::Blunt(form)) if form.name() == MALLET)
}
