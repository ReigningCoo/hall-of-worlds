//! Recipes (recipes plan, `docs/context/design/food-gathering.md`): recipe scrolls, one
//! for every real dish, and each character's recipe book holding the
//! recipes read from scrolls (learnt) and every process they cooked well
//! (their own), and the alchemy formulas they wrote (`Own::Alchemy`).
//! A cooking recipe itself is `cooking::Recipe`.

mod book;
mod craft;
mod favourites;
mod form;
mod write;

pub use book::{Entry, MOST_OWN, Own, RecipeBook, Refused, Removed};
pub use craft::Craft;
pub use favourites::{FavouriteRefused, MOST_FAVOURITES};
pub use form::{RECIPE_GRAMS, RecipeForm, dev_recipe, new_item};
pub use write::{MOST_NAME_CHARS, fitting_name};

#[cfg(test)]
mod draft_tests;
#[cfg(test)]
mod tests;
