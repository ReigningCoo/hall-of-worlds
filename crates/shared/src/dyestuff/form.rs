//! `DyestuffForm`: which bought dyestuff an item is (`ItemForm::Dyestuff`).

use serde::{Deserialize, Serialize};

use super::Dyestuff;
use crate::id::Id;
use crate::item::{Item, ItemKind, MadeAt, Shape};
use crate::item_form::ItemForm;

/// Which dyestuff: items of the same one stack.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DyestuffForm {
    pub dyestuff: Dyestuff,
}

impl DyestuffForm {
    /// Its name ("Kermes").
    pub fn name(&self) -> String {
        self.dyestuff.name().to_owned()
    }

    /// One cell.
    pub fn shape(&self) -> Shape {
        Shape::rectangle(1, 1)
    }

    /// What one weighs.
    pub fn grams(&self) -> u32 {
        self.dyestuff.grams()
    }
}

/// `count` of `dyestuff`, counted, without quality.
pub fn new_item(dyestuff: Dyestuff, count: u32, id: Id, made_at: Option<MadeAt>) -> Item {
    let mut item = Item::new(id, ItemKind::Dyestuff);
    item.count = count.max(1);
    item.made_at = made_at;
    item.form = Some(ItemForm::Dyestuff(DyestuffForm { dyestuff }));
    item
}

impl Item {
    /// Which dyestuff it is, if it is one.
    pub fn dyestuff(&self) -> Option<&DyestuffForm> {
        match &self.form {
            Some(ItemForm::Dyestuff(dyestuff)) => Some(dyestuff),
            _ => None,
        }
    }
}
