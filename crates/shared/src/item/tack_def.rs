//! Tack's rows of the table of kinds (`def.rs`; `shared::tack`): worn by
//! beasts as containers, their grids by the size they were made for
//! (`Item::container`, `tack::pack_grid`); the Medium one here. Straps
//! buckle, so each fits a size either way.

use super::item_def::{bag, wear};
use super::{ItemDef, ItemKind, Shape};
use crate::creature::{Layer, Location};
use crate::tack::Tack;

impl ItemKind {
    /// Whether its row is in this file: a piece of tack.
    pub(super) const fn has_tack_row(self) -> bool {
        Tack::of(self).is_some()
    }

    pub(super) const fn tack_def(self) -> ItemDef {
        let (name, grams, shape, layer, location) = match self {
            Self::PackBelt => ("Pack Belt", 600, (4, 2), Layer::Skin, Location::Torso),
            Self::Saddle => ("Saddle", 9_000, (4, 3), Layer::Outer, Location::Torso),
            _ => ("Pet Collar", 250, (3, 2), Layer::Skin, Location::Neck),
        };
        let locations: &'static [Location] = match location {
            Location::Neck => &[Location::Neck],
            _ => &[Location::Torso],
        };
        bag(
            name,
            grams,
            Shape::rectangle(shape.0, shape.1),
            (2, 2),
            None,
            None,
        )
        .worn(wear(layer, locations, (1, 1), true))
    }
}
