//! Glassblowing's tools' rows of the table of kinds (`def.rs`, glass and
//! pottery plan PR 2): the four carried tools (`glassblowing::Tool`), put on
//! a Glass Furnace (`crafting_bench::GLASS_FURNACE_TOOLS`) or carried; the
//! lehr is the furnace's own. Weights first guesses.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    /// Whether it is one of Glassblowing's tools.
    pub const fn is_glassblowing_tool(self) -> bool {
        matches!(
            self,
            Self::GlassPot | Self::BlowingIron | Self::Jacks | Self::Pontil
        )
    }

    pub(super) const fn glassblowing_def(self) -> ItemDef {
        match self {
            // A fireclay pot the batch melts in, set into the furnace.
            Self::GlassPot => plain("Glass Pot", 4000, Shape::rectangle(2, 2)),
            // A long iron tube to gather and blow the glass.
            Self::BlowingIron => plain("Blowing Iron", 1500, Shape::rectangle(1, 4)),
            // Sprung tongs that neck, open and shape the hot glass.
            Self::Jacks => plain("Jacks", 400, Shape::rectangle(1, 2)),
            // The pontil (punty) rod a piece is moved onto to finish it.
            _ => plain("Pontil", 1000, Shape::rectangle(1, 4)),
        }
    }
}
