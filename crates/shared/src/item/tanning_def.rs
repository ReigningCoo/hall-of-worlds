//! Tanning's raw goods' rows of the table of kinds (`def.rs`, leatherwork
//! plan PR 3): Tanbark and Alum, which go into a Tannery's Vat with a hide
//! (`shared::tanning`). Counted without quality, as the Retort's solids;
//! sold by leatherworkers. Weights are first guesses.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};
use crate::tanning::{ALUM_GRAMS, TANBARK_GRAMS};

impl ItemKind {
    pub(super) const fn tanning_def(self) -> ItemDef {
        let name = match self {
            Self::Tanbark => "Tanbark",
            _ => "Alum",
        };
        let grams = match self {
            Self::Tanbark => TANBARK_GRAMS,
            _ => ALUM_GRAMS,
        };
        plain(name, grams, Shape::rectangle(1, 1))
            .without_quality()
            .counted()
    }
}
