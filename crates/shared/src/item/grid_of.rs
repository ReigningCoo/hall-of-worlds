//! An item's own grid: its kind's (`ItemDef::container`), or a shield's
//! hollow, which only some shields have (`shield::ShieldForm::hollow`), or
//! tack's pack by its size (`tack::pack_grid`).

use super::{ContainerDef, Item};
use crate::item_form::ItemForm;

impl Item {
    /// The grid inside it and what it takes, if it has one.
    pub fn container(&self) -> Option<ContainerDef> {
        match &self.form {
            Some(ItemForm::Shield(shield)) => shield.hollow(),
            // Tack's pack, by the size it was made for (`shared::tack`).
            _ if let Some(tack) = self.tack() => Some(crate::tack::pack_grid(tack, self.made.size)),
            _ => self.kind.def().container,
        }
    }
}
