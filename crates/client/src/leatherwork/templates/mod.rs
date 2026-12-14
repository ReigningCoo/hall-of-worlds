//! The Leatherwork panel's Templates tab (owner's name for its designs page,
//! leatherwork plan; on `craft_panel`'s designs tab): a template written at
//! the top (a kind Leatherwork makes, a dropdown for each option, the Name
//! box, Write: `RecipeAsk::WriteDraft` for `recipe::Craft::Leatherwork`),
//! and the templates written, favourites first, each with what it makes,
//! its name in ink, its options and the beyond-skill note by Leatherwork,
//! the star, Use (onto the Work tab, the tools it is made with laid out
//! when the row is empty) and Remove (asked first).

mod answer;
mod markup;
mod show;

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::leatherwork::Product;
use shared::recipe::Entry;

use crate::craft_panel::DraftWriter;

pub(super) use answer::answer_templates;
#[cfg(any(test, all(feature = "debug-api", not(target_arch = "wasm32"))))]
pub(super) use answer::use_template;
pub(super) use show::{show_templates, spawn_book};

/// The tab bar's tabs.
pub(super) const TABS: [&str; 2] = ["Work", "Templates"];

/// The book's own form (`craft_designs!`), inside the panel's `book_page`.
const FORM: &str = "templates";

/// On the Leatherwork panel's `book_page`: the book's form goes in it.
#[derive(Component)]
pub(super) struct TemplatesPage;

/// The Templates tab: which tab is shown, the template being written, the
/// templates listed (a row's index is its place here), and the one whose
/// removal is being asked about.
#[derive(Resource)]
pub(super) struct Templates {
    /// The panel's document these were shown on: a new one starts on the
    /// Work tab.
    pub(super) document: Option<Entity>,
    /// The book's own document, in the panel's `book_page`.
    pub(super) book: Option<Entity>,
    pub(super) tab: usize,
    pub(super) writer: DraftWriter,
    pub(super) listed: Vec<Entry>,
    /// What the list was last drawn for: the book's document, Leatherwork's
    /// percent and whether a run was under way.
    pub(super) drawn_for: Option<(Entity, u32, bool)>,
    pub(super) asking: Option<Entry>,
}

impl Default for Templates {
    /// The writer keeps trap kinds to Leatherwork's own pieces.
    fn default() -> Self {
        let mut writer = DraftWriter::default();
        writer.only = crate::craft_panel::trap_only(shared::trap::TrapCraft::Leatherwork);
        Self {
            document: None,
            book: None,
            tab: 0,
            writer,
            listed: Vec::new(),
            drawn_for: None,
            asking: None,
        }
    }
}

/// Every kind Leatherwork makes, in `ItemKind::ALL`'s order.
pub(super) fn kinds() -> Vec<ItemKind> {
    (ItemKind::ALL.into_iter())
        .filter(|&kind| Product::all().any(|product| product.kind == kind))
        .collect()
}

#[cfg(test)]
mod tests;
