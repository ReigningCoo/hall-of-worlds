//! Dyeing's raw goods' rows of the table of kinds (`def.rs`, tailoring plan
//! PR 1): bought dyestuffs (`shared::dyestuff`, their weight in the form) and
//! Alum Stone. Counted without quality, as Tanbark and Alum.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};
use crate::dyestuff::ALUM_STONE_GRAMS;

impl ItemKind {
    pub(super) const fn dye_def(self) -> ItemDef {
        let (name, grams) = match self {
            Self::Dyestuff => ("Dyestuff", 50),
            _ => ("Alum Stone", ALUM_STONE_GRAMS),
        };
        plain(name, grams, Shape::rectangle(1, 1))
            .without_quality()
            .counted()
    }
}
