//! The Woodwork panel's Plans tab (owner's name for its designs page,
//! woodwork plan PR 4; on `craft_panel`'s designs tab): a plan written at
//! the top (a kind Woodwork makes, a dropdown for each option, the Name box,
//! Write: `RecipeAsk::WriteDraft` for `recipe::Craft::Woodwork`), and the
//! plans written, favourites first, each with what it makes, its name in
//! ink, its options and the beyond-skill note, the star, Use (onto the
//! Woodwork tab, its tools laid out when the row is empty) and Remove
//! (asked first).

mod answer;
mod markup;
mod show;

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::part::HeadOf;
use shared::recipe::Entry;
use shared::woodwork::{OPTIONS, PRODUCTS};

use crate::craft_panel::DraftWriter;

pub(super) use answer::answer_plans;
#[cfg(any(test, all(feature = "debug-api", not(target_arch = "wasm32"))))]
pub(super) use answer::use_plan;
pub(super) use show::{show_plans, spawn_book};

/// The tab bar's tabs.
pub(super) const TABS: [&str; 2] = ["Woodwork", "Plans"];

/// The book's own form (`craft_designs!`), inside the panel's `book_page`.
const FORM: &str = "plans";

/// On the Woodwork panel's `book_page`: the book's form goes in it.
#[derive(Component)]
pub(super) struct PlansPage;

/// The Plans tab: which tab is shown, the plan being written, the plans
/// listed (a row's index is its place here), and the one whose removal is
/// being asked about.
#[derive(Resource)]
pub(super) struct Plans {
    /// The panel's document these were shown on: a new one starts on the
    /// Woodwork tab.
    pub(super) document: Option<Entity>,
    /// The book's own document, in the panel's `book_page`.
    pub(super) book: Option<Entity>,
    pub(super) tab: usize,
    pub(super) writer: DraftWriter,
    pub(super) listed: Vec<Entry>,
    /// What the list was last drawn for: the book's document, the Woodwork
    /// skill and whether a run was under way.
    pub(super) drawn_for: Option<(Entity, u32, bool)>,
    pub(super) asking: Option<Entry>,
}

impl Default for Plans {
    /// The writer keeps trap kinds to Woodwork's own pieces.
    fn default() -> Self {
        let mut writer = DraftWriter::default();
        writer.table = Some(OPTIONS);
        writer.only = crate::craft_panel::trap_only(shared::trap::TrapCraft::Woodwork);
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

/// Every kind Woodwork makes, in the order the writer lists them.
pub(super) fn kinds() -> Vec<ItemKind> {
    let mut kinds: Vec<ItemKind> = PRODUCTS.iter().map(|product| product.kind).collect();
    // Hafted weapons, made from Smithing's heads (PR 10).
    for head in HeadOf::ALL {
        if !kinds.contains(&head.kind()) {
            kinds.push(head.kind());
        }
    }
    kinds
}

#[cfg(test)]
mod options_tests;
#[cfg(test)]
mod tests;
