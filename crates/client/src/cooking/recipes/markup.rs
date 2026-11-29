//! The Recipes tab's markup (`craft_panel::craft_book!`): a word on what to
//! do, the list (a row per recipe: the dish's picture, its name (own ones in
//! ink) and where it is from, the beyond-skill note, the favourite star,
//! Read, Make, Remove), and the question before removing.

use crate::dom::Template;
use crate::{craft_book, html};

pub(super) static RECIPE_BOOK: Template = html!(
    "cooking.recipes",
    craft_book!(
        "recipe_book",
        "Read a recipe, or Make it: its steps go onto the Cook tab, filled from what you carry, with anything missing shown in red. Recipe scrolls are read by dropping them on yourself. Favourites stay at the top.",
        "Your recipe book is empty. Read a recipe scroll, or cook something: whatever you cook is remembered here.",
        "Remove recipe",
        "item",
        "Make",
        "Read"
    )
);
