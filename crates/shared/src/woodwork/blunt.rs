//! Wooden blunt weapons (woodwork plan PR 8): clubs, staves, sticks,
//! mallets and mauls, and flails, made wholly of wood. Each is rolled as a
//! blunt weapon of its family with an oak head (`BLUNT_ROLL_WOOD`), so only
//! rows whose head may be wood come up, then made wholly of the wood it was
//! made from (`blunt::BluntForm::in_wood`): any wood will do, though the
//! table's heads list only a few.

use crate::item::Item;
use crate::item_form::ItemForm;
use crate::material::Material;

/// The wood a blunt weapon is rolled in: every wooden row's head may be oak.
pub const BLUNT_ROLL_WOOD: Material = Material::Oak;

/// `item`, if a blunt weapon, made wholly of `wood`.
pub fn blunt_in_wood(item: &mut Item, wood: Material) {
    if let Some(ItemForm::Blunt(form)) = &mut item.form {
        form.in_wood(wood);
    }
}
