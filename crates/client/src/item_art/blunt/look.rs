//! What can be seen of a blunt weapon.

use shared::blunt::{BluntForm, Hidden};
use shared::item::Item;

/// A blunt weapon's look: its form with lengths to the nearest centimetre and
/// nothing that doesn't show (a hidden part stays hidden), so nearly the same
/// weapons share a picture, and the cells it takes up.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BluntLook {
    pub(in crate::item_art) form: BluntForm,
    /// What it takes up, wide and long, not turned.
    pub(in crate::item_art) cells: (u8, u8),
}

impl BluntLook {
    /// The look of this form at these cells.
    pub(in crate::item_art) fn new(form: &BluntForm, cells: (u8, u8)) -> Self {
        let centimetre = |mm: u16| (mm + 5) / 10 * 10;
        Self {
            form: BluntForm {
                head: centimetre(form.head),
                handle: centimetre(form.handle),
                // Thin cords and lashes keep theirs, as a step would change them.
                girth: if form.girth < 200 {
                    form.girth
                } else {
                    (form.girth + 25) / 50 * 50
                },
                hidden: Hidden::None,
                generic_only: false,
                ..*form
            },
            cells,
        }
    }
}

/// How a blunt weapon looks.
pub(in crate::item_art) fn blunt_look(item: &Item, form: &BluntForm) -> BluntLook {
    let shape = item.shape();
    BluntLook::new(form, (shape.width, shape.height))
}
