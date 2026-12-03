//! The smith's hammer: blunt weapons' Hammer or Sledgehammer, as Woodwork's
//! Mallet is blunt weapons' Mallet, rather than a second item of its own.
//! Needed with the tongs for every hot step, though not a step itself.

use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;

/// The rows of blunt weapons' hammers (`blunt::table`) a smith works with:
/// the hand hammer and the striker's sledge.
pub const SMITHS_HAMMERS: [&str; 2] = ["Hammer", "Sledgehammer"];

/// Whether `item` serves as a smith's hammer.
pub fn is_smiths_hammer(item: &Item) -> bool {
    item.kind == ItemKind::Hammer
        && matches!(&item.form, Some(ItemForm::Blunt(form)) if SMITHS_HAMMERS.contains(&form.name()))
}
