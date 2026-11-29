//! The Codex tab's markup (`craft_panel::craft_book!`): a word on what to
//! do, the list (a row per formula: what it makes, its name in ink and its
//! steps, the favourite star, Make, Remove), and the question before
//! removing.

use crate::dom::Template;
use crate::{craft_book, html};

pub(super) static CODEX_BOOK: Template = html!(
    "alchemy.codex",
    craft_book!(
        "codex",
        "Make a formula: its steps go onto the Mix tab, filled from what you carry, with anything missing shown in red. Write a process on the Mix tab to add it here. Favourites stay at the top.",
        "Your Codex is empty. Build a process on the Mix tab, name it, and press Write.",
        "Remove formula",
        "item",
        "Make"
    )
);
