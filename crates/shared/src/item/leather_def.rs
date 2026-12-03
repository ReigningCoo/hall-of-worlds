//! Leatherwork's rows of the table of kinds (`def.rs`, leatherwork plan
//! PR 4): its four tools (`leatherwork::Tool`), put on a Leatherworker's
//! Bench (`crafting_bench::LEATHER_BENCH_TOOLS`) or carried, and its two
//! parts, straps and leather cords, counted, whose form
//! (`leatherwork::LaceForm`) says their leather. Weights first guesses.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};
use crate::leatherwork::{CORD_GRAMS, STRAP_GRAMS};

impl ItemKind {
    /// Whether it is one of Leatherwork's tools.
    pub const fn is_leather_tool(self) -> bool {
        matches!(
            self,
            Self::RoundKnife | Self::Awl | Self::Last | Self::Stamps
        )
    }

    /// Whether it is one of Leatherwork's parts: a strap or a leather cord.
    pub const fn is_lace(self) -> bool {
        matches!(self, Self::Strap | Self::LeatherCord)
    }

    pub(super) const fn leather_def(self) -> ItemDef {
        let square = Shape::rectangle(1, 1);
        match self {
            // A half-moon blade on a short handle, for cutting leather.
            Self::RoundKnife => plain("Round Knife", 200, square),
            // A diamond-pointed awl in a wooden haft, with needles.
            Self::Awl => plain("Awl", 60, square),
            // A carved wooden foot to shape shoes and mould leather on.
            Self::Last => plain("Last", 700, Shape::rectangle(1, 2)),
            // A roll of tooling stamps, a mallet and dye pots.
            Self::Stamps => plain("Stamps", 900, Shape::rectangle(2, 1)),
            Self::Strap => plain("Strap", STRAP_GRAMS, square).counted(),
            _ => plain("Leather Cord", CORD_GRAMS, square).counted(),
        }
    }
}
