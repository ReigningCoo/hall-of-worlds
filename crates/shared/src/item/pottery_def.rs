//! Pottery's tools' rows of the table of kinds (`def.rs`, glass and pottery
//! plan PR 3): the three carried tools (`pottery::Tool`), put on a Potter's
//! Wheel (`crafting_bench::POTTERS_WHEEL_TOOLS`) or carried; the wheel and
//! the kiln are the benches' own. Weights first guesses.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    /// Whether it is one of Pottery's tools.
    pub const fn is_pottery_tool(self) -> bool {
        matches!(self, Self::WedgingWire | Self::TurningTool | Self::GlazeMop)
    }

    pub(super) const fn pottery_def(self) -> ItemDef {
        match self {
            // A wire between two toggles, to cut and slam the clay.
            Self::WedgingWire => plain("Wedging Wire", 50, Shape::rectangle(1, 1)),
            // A looped steel trimming tool to turn a foot and trim the pot.
            Self::TurningTool => plain("Turning Tool", 80, Shape::rectangle(1, 2)),
            // A soft brush of hair to lay the glaze on.
            _ => plain("Glaze Mop", 60, Shape::rectangle(1, 2)),
        }
    }
}
