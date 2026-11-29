//! The Alchemy panel's Codex tab (crafting panels plan PR 6, on
//! `craft_panel`'s book rows): the formulas written on the Mix tab
//! (`shared::recipe::Own::Alchemy`), favourites first, then latest first,
//! each row what it makes with its popup, its name in ink, its steps, the
//! favourite star, Make (onto the Mix tab, filled from what is carried,
//! anything missing as red ghosts) and Remove (asked first).

mod answer;
mod markup;
mod picture;
mod show;

use bevy::prelude::*;
use shared::recipe::Entry;

pub(super) use answer::answer_codex;
pub(super) use show::{show_codex, spawn_book};

/// The tab bar's tabs.
pub(super) const TABS: [&str; 2] = ["Mix", "Codex"];

/// The book's own form (`craft_book!`), inside the panel's `book_page`.
const FORM: &str = "codex";

/// On the Alchemy panel's `book_page`: the book's form goes in it.
#[derive(Component)]
pub(super) struct CodexPage;

/// The Codex tab: which tab is shown, the formulas listed (a row's index is
/// its place here), and the one whose removal is being asked about.
#[derive(Resource, Default)]
pub(super) struct Codex {
    /// The panel's document these were shown on: a new one starts on Mix.
    pub(super) document: Option<Entity>,
    /// The book's own document, in the panel's `book_page`.
    pub(super) book: Option<Entity>,
    pub(super) tab: usize,
    pub(super) listed: Vec<Entry>,
    /// What the list was last drawn for: the book's document, the Alchemy
    /// skill and whether a run was under way.
    pub(super) drawn_for: Option<(Entity, u32, bool)>,
    pub(super) asking: Option<Entry>,
}

/// Whether `entry` is a written formula, for the Codex.
fn in_codex(entry: &Entry) -> bool {
    matches!(entry, Entry::Own(shared::recipe::Own::Alchemy { .. }))
}

#[cfg(test)]
mod tests;
