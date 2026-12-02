//! Woodworking tools' rows of the table of kinds (`def.rs`, woodwork plan
//! PR 1): the Saw, Froe, Drawknife and Chisel Woodwork's steps use
//! (`woodwork::Tool::of_item`), put on a Workbench
//! (`crafting_bench::WORKBENCH_TOOLS`) or carried. The Axe is any one-handed
//! axe and the Mallet blunt weapons' Mallet; the Lathe is the Workbench's
//! own. Weights first guesses.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    pub(super) const fn woodwork_def(self) -> ItemDef {
        match self {
            // A hand saw: a steel blade on a wooden grip.
            Self::Saw => plain("Saw", 800, Shape::rectangle(1, 3)),
            // A froe: an iron blade at right angles to its handle.
            Self::Froe => plain("Froe", 1000, Shape::rectangle(1, 2)),
            // A drawknife: a long blade with a handle at each end.
            Self::Drawknife => plain("Drawknife", 600, Shape::rectangle(2, 1)),
            // A wood chisel with a wooden handle.
            _ => plain("Chisel", 250, Shape::rectangle(1, 1)),
        }
    }
}
