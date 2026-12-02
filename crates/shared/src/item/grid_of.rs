//! An item's own grid: its kind's (`ItemDef::container`), or a shield's
//! hollow, which only some shields have (`shield::ShieldForm::hollow`).

use super::{ContainerDef, Item};
use crate::item_form::ItemForm;

impl Item {
    /// The grid inside it and what it takes, if it has one.
    pub fn container(&self) -> Option<ContainerDef> {
        match &self.form {
            Some(ItemForm::Shield(shield)) => shield.hollow(),
            _ => self.kind.def().container,
        }
    }
}
