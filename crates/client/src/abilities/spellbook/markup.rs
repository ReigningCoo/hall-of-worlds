//! The Grimoire's markup (`craft_panel::craft_book!`): a word on what to do,
//! the list (a row per spell: picture, name and Mana, the favourite star,
//! Scribe (its open button), Edit, Remove), and the question before removing.

use crate::dom::Template;
use crate::{craft_book, html};

pub(super) static SPELLBOOK: Template = html!(
    "abilities.spellbook",
    craft_book!(
        "spellbook",
        "Drag a spell onto the action bar, or click it to cast it. Scribe writes it on a scroll with Parchment, Ink and its Mana. Edit puts it on the Design tab to change; Replace there keeps the change. Favourites stay at the top.",
        "Your spellbook is empty.",
        "Remove spell",
        "ability",
        "Edit",
        "Scribe"
    )
);
