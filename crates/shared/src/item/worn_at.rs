//! Where a worn item is: held in a hand, or (a shield) slung on the back
//! (shields plan PR 6), which its form says (`ShieldForm::slung`).

use super::Item;
use crate::creature::{Layer, Location};
use crate::item_form::ItemForm;

impl Item {
    /// Whether it is a shield slung on the back (when worn).
    pub fn is_slung(&self) -> bool {
        matches!(&self.form, Some(ItemForm::Shield(shield)) if shield.slung)
    }

    /// It taken off: a slung shield is no longer slung, so nothing reads it
    /// as being on the back (its bonuses, `bonus::item_bonuses`).
    pub fn taken_off(mut self) -> Self {
        if let Some(ItemForm::Shield(shield)) = &mut self.form {
            shield.slung = false;
        }
        self
    }

    /// The layer it takes where it is worn: its kind's, or Over on the back
    /// for a slung shield, over a pack or a cloak.
    pub fn worn_layer(&self) -> Option<Layer> {
        let wear = self.kind.def().wear?;
        Some(if self.is_slung() {
            Layer::Over
        } else {
            wear.layer
        })
    }

    /// Whether it is held in a hand when worn: a weapon, a tool, a lantern
    /// or a shield not slung.
    pub fn is_held(&self) -> bool {
        self.worn_locations().contains(&Location::Held)
    }
}
