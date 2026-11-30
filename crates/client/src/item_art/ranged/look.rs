//! What can be seen of a ranged weapon or a piece of ammunition.

use shared::item::Item;
use shared::ranged::{AmmoForm, RangedForm};

/// A ranged weapon's look: its form with the length to the nearest centimetre
/// and nothing that doesn't show (its draw weight), so nearly the same weapons
/// share a picture, and the cells it takes up.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RangedLook {
    pub(in crate::item_art) form: RangedForm,
    /// What it takes up, wide and long, not turned.
    pub(in crate::item_art) cells: (u8, u8),
}

/// A piece of ammunition's look: its make and shaft, and its cells.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AmmoLook {
    pub(in crate::item_art) form: AmmoForm,
    pub(in crate::item_art) cells: (u8, u8),
}

/// How a ranged weapon looks.
pub(in crate::item_art) fn ranged_look(item: &Item, form: &RangedForm) -> RangedLook {
    let shape = item.shape();
    RangedLook {
        form: RangedForm {
            length: (form.length + 5) / 10 * 10,
            draw: 0,
            generic_only: false,
            ..*form
        },
        cells: (shape.width, shape.height),
    }
}

/// How a piece of ammunition looks.
pub(in crate::item_art) fn ammo_look(item: &Item, form: &AmmoForm) -> AmmoLook {
    let shape = item.shape();
    AmmoLook {
        form: *form,
        cells: (shape.width, shape.height),
    }
}
