//! The Tailoring panel's Designs tab (owner's name for its designs page,
//! tailoring plan; on `craft_panel`'s designs tab): a design written at
//! the top (a kind Tailoring makes, a dropdown for each option, the Name
//! box, Write: `RecipeAsk::WriteDraft` for `recipe::Craft::Tailoring`),
//! and the designs written, favourites first, each with what it makes,
//! its name in ink, its options and the beyond-skill note by Tailoring,
//! the star, Use (onto the Tailoring tab, the tools it is made with laid out
//! when the row is empty) and Remove (asked first).

mod answer;
mod markup;
mod show;

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::recipe::Entry;
use shared::tailoring::Product;

use crate::craft_panel::DraftWriter;

pub(super) use answer::answer_designs;
#[cfg(any(test, all(feature = "debug-api", not(target_arch = "wasm32"))))]
pub(super) use answer::use_design;
pub(super) use show::{show_designs, spawn_book};

/// The tab bar's tabs.
pub(super) const TABS: [&str; 2] = ["Tailoring", "Designs"];

/// The book's own form (`craft_designs!`), inside the panel's `book_page`.
const FORM: &str = "designs";

/// On the Tailoring panel's `book_page`: the book's form goes in it.
#[derive(Component)]
pub(super) struct DesignsPage;

/// The Designs tab: which tab is shown, the design being written, the
/// designs listed (a row's index is its place here), and the one whose
/// removal is being asked about.
#[derive(Resource, Default)]
pub(super) struct Designs {
    /// The panel's document these were shown on: a new one starts on the
    /// Tailoring tab.
    pub(super) document: Option<Entity>,
    /// The book's own document, in the panel's `book_page`.
    pub(super) book: Option<Entity>,
    pub(super) tab: usize,
    pub(super) writer: DraftWriter,
    pub(super) listed: Vec<Entry>,
    /// What the list was last drawn for: the book's document, Tailoring's
    /// percent and whether a run was under way.
    pub(super) drawn_for: Option<(Entity, u32, bool)>,
    pub(super) asking: Option<Entry>,
}

/// Every kind Tailoring makes, in `ItemKind::ALL`'s order.
pub(super) fn kinds() -> Vec<ItemKind> {
    (ItemKind::ALL.into_iter())
        .filter(|&kind| Product::all().any(|product| product.kind == kind))
        .collect()
}

#[cfg(test)]
mod tests;
