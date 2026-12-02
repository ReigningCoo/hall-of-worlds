//! What can be seen of a shield.

use shared::item::Item;
use shared::shield::ShieldForm;

/// A shield's look: its form without what doesn't show (its name, a strap
/// to sling it by, the darts its hollow holds), and the cells it takes up.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ShieldLook {
    pub(in crate::item_art) form: ShieldForm,
    /// What it takes up, wide and long, not turned.
    pub(in crate::item_art) cells: (u8, u8),
    /// Slung on the back of a creature's model (shields plan PR 6), not in a
    /// hand: never for a picture of it alone.
    pub(in crate::item_art) slung: bool,
}

impl ShieldLook {
    pub(in crate::item_art) fn new(form: &ShieldForm, cells: (u8, u8)) -> Self {
        Self {
            form: ShieldForm {
                guige: false,
                darts: 0,
                generic_only: false,
                slung: false,
                placed: None,
                ..*form
            },
            cells,
            slung: form.slung,
        }
    }
}

/// How a shield looks.
pub(in crate::item_art) fn shield_look(item: &Item, form: &ShieldForm) -> ShieldLook {
    let shape = item.shape();
    ShieldLook {
        slung: false,
        ..ShieldLook::new(form, (shape.width, shape.height))
    }
}
