//! The Glassblowing panel's Forms tab (owner's name for its designs page,
//! glass and pottery plan; on `craft_panel`'s designs tab): a form written
//! at the top (a kind glass makes, a dropdown for each option, the Name box,
//! Write: `RecipeAsk::WriteDraft` for `recipe::Craft::Glassblowing`), and
//! the forms written, favourites first, each with what it makes, its name in
//! ink, its options and the beyond-skill note by Glassblowing, the star, Use
//! (onto the Glassblowing tab, the tools it is blown with laid out when the
//! row is empty) and Remove (asked first).

mod answer;
mod markup;
mod show;

use bevy::prelude::*;
use shared::glassblowing::{GLASS_VESSELS, PRODUCTS};
use shared::item::ItemKind;
use shared::material::Material;
use shared::recipe::Entry;

use crate::craft_panel::{DraftWriter, OptionValue};

pub(super) use answer::answer_forms;
#[cfg(any(test, all(feature = "debug-api", not(target_arch = "wasm32"))))]
pub(super) use answer::use_form;
pub(super) use show::{show_forms, spawn_book};

/// The tab bar's tabs.
pub(super) const TABS: [&str; 2] = ["Glassblowing", "Forms"];

/// The book's own form (`craft_designs!`), inside the panel's `book_page`;
/// not plain `forms`, so the Pottery panel's may be open beside it.
const FORM: &str = "glass_forms";

/// On the Glassblowing panel's `book_page`: the book's form goes in it.
#[derive(Component)]
pub(super) struct FormsPage;

/// The Forms tab: which tab is shown, the form being written, the forms
/// listed (a row's index is its place here), and the one whose removal is
/// being asked about.
#[derive(Resource)]
pub(super) struct Forms {
    /// The panel's document these were shown on: a new one starts on the
    /// Glassblowing tab.
    pub(super) document: Option<Entity>,
    /// The book's own document, in the panel's `book_page`.
    pub(super) book: Option<Entity>,
    pub(super) tab: usize,
    pub(super) writer: DraftWriter,
    pub(super) listed: Vec<Entry>,
    /// What the list was last drawn for: the book's document,
    /// Glassblowing's percent and whether a run was under way.
    pub(super) drawn_for: Option<(Entity, u32, bool)>,
    pub(super) asking: Option<Entry>,
}

impl Default for Forms {
    fn default() -> Self {
        let mut writer = DraftWriter::default();
        writer.only = only();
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

/// What the writer's dropdowns are kept to: glass, and the glass vessels.
pub(super) fn only() -> Vec<OptionValue> {
    let glass = std::iter::once(OptionValue::Material(Material::Glass));
    let vessels = GLASS_VESSELS
        .iter()
        .map(|&vessel| OptionValue::Vessel(vessel));
    glass.chain(vessels).collect()
}

/// Every kind glass makes (`glassblowing::PRODUCTS`), in `ItemKind::ALL`'s
/// order.
pub(super) fn kinds() -> Vec<ItemKind> {
    (ItemKind::ALL.into_iter())
        .filter(|&kind| PRODUCTS.iter().any(|product| product.kind == kind))
        .collect()
}

#[cfg(test)]
mod tests;
