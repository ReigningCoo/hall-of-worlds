//! Jewellery's tools' rows of the table of kinds (`def.rs`, jewellery plan
//! PR 1): the five of its own (`jewellery::Tool`), carried or put on a
//! Jeweller's Bench (`crafting_bench::JEWELLERS_BENCH_TOOLS`) beside
//! Smithing's Crucible and Draw Plate. Weights first guesses.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    /// Whether it is one of Jewellery's own tools.
    pub const fn is_jewellery_tool(self) -> bool {
        matches!(
            self,
            Self::JewellersHammer | Self::Pliers | Self::Blowpipe | Self::Graver | Self::Burnisher
        )
    }

    pub(super) const fn jewellery_def(self) -> ItemDef {
        let square = Shape::rectangle(1, 1);
        match self {
            // A small planishing hammer with its tapered ring mandrel.
            Self::JewellersHammer => plain("Jeweller's Hammer", 500, Shape::rectangle(1, 2)),
            // Round- and flat-nosed pliers, with snips.
            Self::Pliers => plain("Pliers", 150, square),
            // A bent brass tube to blow a flame onto solder.
            Self::Blowpipe => plain("Blowpipe", 80, square),
            // Steel gravers and a pitch bowl to hold the work.
            Self::Graver => plain("Graver", 250, square),
            // A polished steel or agate burnisher, with pushers for settings.
            _ => plain("Burnisher", 60, square),
        }
    }
}
