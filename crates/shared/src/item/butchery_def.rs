//! Butchery's rows of the table of kinds (`def.rs`): cuts of meat and other
//! parts taken from corpses (`shared::butchery`), whose forms say their
//! animal, name, cells and weight. Each its own item, with quality.

use super::item_def::plain;
use super::{ItemDef, ItemKind, Shape};

impl ItemKind {
    pub(super) const fn butchery_def(self) -> ItemDef {
        match self {
            Self::Meat => plain("Meat", 2000, Shape::rectangle(2, 1)),
            _ => plain("Animal Part", 200, Shape::rectangle(1, 1)),
        }
    }
}
