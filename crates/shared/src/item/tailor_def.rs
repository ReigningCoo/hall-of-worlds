//! Tailoring's rows of the table of kinds (`def.rs`, tailoring plan PR 3):
//! its six tools (`tailoring::Tool`), carried, or put on a bench of
//! PR 4's. Weights first guesses.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    /// Whether it is one of Tailoring's tools.
    pub const fn is_tailor_tool(self) -> bool {
        matches!(
            self,
            Self::Cards | Self::Spindle | Self::BandLoom | Self::Vat | Self::Shears | Self::Needle
        )
    }

    pub(super) const fn tailor_def(self) -> ItemDef {
        let square = Shape::rectangle(1, 1);
        match self {
            // A pair of wooden paddles set with wire teeth (or wool combs).
            Self::Cards => plain("Cards", 600, Shape::rectangle(2, 1)),
            // A drop spindle and its whorl, with a distaff.
            Self::Spindle => plain("Spindle", 150, Shape::rectangle(1, 2)),
            // A small rigid-heddle loom for narrow bands, belts and trims.
            Self::BandLoom => plain("Band Loom", 1500, Shape::rectangle(2, 2)),
            // A copper dye vat with its stirring stick, set over a fire.
            Self::Vat => plain("Vat", 4000, Shape::rectangle(2, 2)),
            // Iron shears, chalk and a measuring cord.
            Self::Shears => plain("Shears", 300, square),
            // A needle case of needles, pins and a thimble.
            _ => plain("Needle", 30, square),
        }
    }
}
