//! Each row's picture: the dish its recipe makes, cooked by the usual foods
//! at Common at a hearth (as `shared::cooking::makes` does), kept in
//! `common::KnownItems` under a stand-in id so the row's `object` shows it,
//! with its popup (name, weight, value) on resting the pointer there.

use shared::cooking::{CookingSkills, Dishes, Heat, Ingredients, plan};
use shared::id::Id;
use shared::item::{Item, Quality};
use shared::recipe::Entry;

use super::super::reading::Shown;
use super::super::words::output_item;
use crate::common::KnownItems;

/// What tells the Recipes tab's stand-in ids from others' (`Id::stand_in`).
const RECIPE_MARK: u64 = 0x5EC1 << 48;

/// The stand-in id of row `at`'s dish.
pub(super) fn picture_id(at: usize) -> Id {
    Id::stand_in(RECIPE_MARK | at as u64)
}

/// Keeps row `at`'s dish for its picture, and gives the `object`'s `for`:
/// empty (no picture) for a recipe that can't be cooked from its usual
/// foods (one starting from an intermediate) or of another craft.
pub(super) fn keep_picture(known: &mut KnownItems, at: usize, entry: &Entry) -> String {
    let Some(mut item) = dish_item(entry) else {
        return String::new();
    };
    let id = picture_id(at);
    item.id = id;
    known.keep(id, item);
    id.to_string()
}

/// The dish `entry` makes, at Common: the output named as the book names it,
/// else the last one.
pub(super) fn dish_item(entry: &Entry) -> Option<Item> {
    let shown = Shown::of(entry)?;
    let ingredients = Ingredients::built_in();
    let common = Some(Quality::Common);
    let process = shown.recipe.process(ingredients, common, Heat::Hearth)?;
    let dishes = Dishes::built_in();
    let planned = plan(&process, ingredients, dishes, CookingSkills::default()).ok()?;
    let outputs = &planned.outputs;
    let named = outputs
        .iter()
        .find(|o| o.dish.name.name(dishes) == shown.dish);
    let output = named.or(outputs.last())?;
    Some(output_item(output, Quality::Common))
}
