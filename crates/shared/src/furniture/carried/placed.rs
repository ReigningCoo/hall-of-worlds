//! Furniture players put down in their own rooms (woodwork plan PR 6): the
//! piece, the item it came from (given back whole when taken up) and who put
//! it there, kept by the server with the room. Carried furniture found in
//! what is carried.

use super::super::Piece;
use crate::id::Id;
use crate::item::{Inventory, Item};
use crate::item_form::ItemForm;

/// A piece someone put down: only they may take it back.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PlacedPiece {
    pub piece: Piece,
    pub item: Item,
    /// The character who put it there.
    pub by: Id,
}

impl Item {
    /// Its furniture form, for a furniture item.
    pub fn furniture(&self) -> Option<&super::FurnitureForm> {
        match &self.form {
            Some(ItemForm::Furniture(form)) => Some(form),
            _ => None,
        }
    }
}

impl Inventory {
    /// Every furniture item carried (not in the bin), in grid order.
    pub fn furniture_carried(&self) -> Vec<&Item> {
        (self.stacks_where(|top| top.furniture().is_some()))
            .map(|(item, _)| item)
            .filter(|item| !self.in_bin(item.id))
            .collect()
    }

    /// Whether any furniture item is carried: Place is learned so.
    pub fn carries_furniture(&self) -> bool {
        !self.furniture_carried().is_empty()
    }
}
