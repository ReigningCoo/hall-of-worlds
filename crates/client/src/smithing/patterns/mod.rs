//! The Smithing panel's Patterns tab (owner's name for its designs page,
//! smithing plan PR 4; on `craft_panel`'s designs tab): a pattern written at
//! the top (a kind Smithing makes, a dropdown for each option, the Name box,
//! Write: `RecipeAsk::WriteDraft` for `recipe::Craft::Smithing`), and the
//! patterns written, favourites first, each with what it makes, its name in
//! ink, its options and the beyond-skill note by its blank's product
//! sub-skill, the star, Use (onto the Smithing tab, its blank's shaping
//! steps laid out when the row is empty) and Remove (asked first).

mod answer;
mod markup;
mod show;

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::material::Material;
use shared::recipe::Entry;
use shared::smithing::{Blank, OPTIONS};
use shared::stock::Stock;
use shared::trap::TrapCraft;

use crate::craft_panel::{DraftWriter, constructions_only, materials_only, trap_only};

pub(super) use answer::answer_patterns;
#[cfg(any(test, all(feature = "debug-api", not(target_arch = "wasm32"))))]
pub(super) use answer::use_pattern;
pub(super) use show::{show_patterns, spawn_book};

/// The tab bar's tabs.
pub(super) const TABS: [&str; 2] = ["Smithing", "Patterns"];

/// The book's own form (`craft_designs!`), inside the panel's `book_page`.
const FORM: &str = "patterns";

/// On the Smithing panel's `book_page`: the book's form goes in it.
#[derive(Component)]
pub(super) struct PatternsPage;

/// The Patterns tab: which tab is shown, the pattern being written, the
/// patterns listed (a row's index is its place here), and the one whose
/// removal is being asked about.
#[derive(Resource)]
pub(super) struct Patterns {
    /// The panel's document these were shown on: a new one starts on the
    /// Smithing tab.
    pub(super) document: Option<Entity>,
    /// The book's own document, in the panel's `book_page`.
    pub(super) book: Option<Entity>,
    pub(super) tab: usize,
    pub(super) writer: DraftWriter,
    pub(super) listed: Vec<Entry>,
    /// What the list was last drawn for: the book's document, the product
    /// sub-skills' percents and whether a run was under way.
    pub(super) drawn_for: Option<(Entity, [u32; 3], bool)>,
    pub(super) asking: Option<Entry>,
}

impl Default for Patterns {
    /// The writer keeps to the trap pieces, constructions of armour and
    /// metals Smithing works.
    fn default() -> Self {
        let mut writer = DraftWriter::default();
        writer.table = Some(OPTIONS);
        writer.only = trap_only(TrapCraft::Smithing);
        writer.only.extend(constructions_only(|construction| {
            Blank::for_construction(construction).is_some()
        }));
        writer.only.extend(materials_only(&worked()));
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

/// Every material Smithing works: the metals, and dragon scales.
fn worked() -> Vec<Material> {
    [Stock::Ingot.materials(), Stock::DragonScales.materials()].concat()
}

/// Every kind Smithing makes from a blank (blades, blunt weapons' heads,
/// armour of a smithed construction), in `ItemKind::ALL`'s order.
pub(super) fn kinds() -> Vec<ItemKind> {
    (ItemKind::ALL.into_iter())
        .filter(|&kind| Blank::ALL.iter().any(|blank| blank.takes(kind)))
        .collect()
}

#[cfg(test)]
mod options_tests;
#[cfg(test)]
mod tests;
