//! Glass and pottery's raw goods' rows of the table of kinds (`def.rs`,
//! glass and pottery plan PR 1): Sand, Soda, Lime and Grog, and the
//! colourants and glazes (`shared::glass`, `shared::clay`; their weight in
//! the form). Counted without quality, as Tanbark and Alum.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};
use crate::clay::GROG_GRAMS;
use crate::glass::{LIME_GRAMS, SAND_GRAMS, SODA_GRAMS};

impl ItemKind {
    /// Whether it is one of these rows.
    pub(super) const fn is_glass_or_clay_good(self) -> bool {
        matches!(
            self,
            Self::Sand | Self::Soda | Self::Lime | Self::Grog | Self::Colourant | Self::Glaze
        )
    }

    pub(super) const fn glass_def(self) -> ItemDef {
        let (name, grams) = match self {
            Self::Sand => ("Sand", SAND_GRAMS),
            Self::Soda => ("Soda", SODA_GRAMS),
            Self::Lime => ("Lime", LIME_GRAMS),
            Self::Grog => ("Grog", GROG_GRAMS),
            Self::Colourant => ("Colourant", 50),
            _ => ("Glaze", 500),
        };
        plain(name, grams, Shape::rectangle(1, 1))
            .without_quality()
            .counted()
    }
}
