//! The Cooking panel's Recipes tab (recipes plan PR 5, on `craft_panel`'s
//! book rows since crafting panels plan PR 3, `docs/context/design/food-gathering.md`):
//! the tab bar (Cook, Recipes), the recipe book listed favourites first,
//! then latest first, each row the dish's picture with its popup, its name
//! (own recipes in ink) and where it is from, the beyond-skill note, the
//! favourite star, Read (the reading panel), Make (the recipe onto the
//! bench, `ghosts`, then back to the Cook tab) and Remove (asked first: a
//! learnt one read from a scroll gives the scroll back).

mod answer;
mod markup;
mod picture;
mod show;

use bevy::prelude::*;
use shared::recipe::Entry;

pub(super) use answer::answer_recipes;
pub(super) use show::{show_recipes, spawn_book};

/// The tab bar's tabs.
pub(super) const TABS: [&str; 2] = ["Cook", "Recipes"];

/// The book's own form (`craft_book!`), inside the panel's `book_page`.
const FORM: &str = "recipe_book";

/// On the Cooking panel's `book_page`: the book's form goes in it.
#[derive(Component)]
pub(super) struct RecipesPage;

/// The Recipes tab: which tab is shown, the entries listed (a row's index is
/// its place here), and the recipe whose removal is being asked about.
#[derive(Resource, Default)]
pub(super) struct Recipes {
    /// The panel's document these were shown on: a new one starts on Cooking.
    pub(super) document: Option<Entity>,
    /// The book's own document, in the panel's `book_page`.
    pub(super) book: Option<Entity>,
    pub(super) tab: usize,
    pub(super) listed: Vec<Entry>,
    /// What the list was last drawn for: the book's document, the Cooking
    /// skill and whether a run was under way.
    pub(super) drawn_for: Option<(Entity, u32, bool)>,
    pub(super) asking: Option<Entry>,
}

#[cfg(test)]
mod tests;
