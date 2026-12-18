//! The Magic panel's Grimoire tab (magic plan PR 8; on the Magic panel since
//! 2026-11-28, with `craft_panel`'s book rows): the spellbook, each spell a
//! row with its picture, name and Mana, favourites at the top. A spell's
//! picture is dragged onto the action bar like an ability on the Abilities
//! page (`drag.rs`), or clicked or tapped to cast it as its slot would; the
//! star marks a favourite, Scribe writes it on a scroll (`scribe.rs`), Edit
//! puts it on the Design tab to change, and
//! Remove asks first. Every change is asked of the server (`SpellbookAsk`),
//! which answers with the sheet.

mod answer;
mod markup;
mod names;
mod scribe;
mod show;

use bevy::prelude::*;
use shared::spell::BookSpell;
use shared::spell::Spell;

pub(super) use answer::answer_spellbook;
pub(super) use names::{name_spells, spell_id};
pub(super) use scribe::grey_scribe;
pub(super) use show::{show_spellbook, spawn_spellbook};

/// Where the page's ids are.
const FORM: &str = "spellbook";

/// The Grimoire: the page's document, the spells listed (a row's index is
/// its place here) with the Mana shown for each, and the spell whose removal
/// is being asked about.
#[derive(Resource, Default)]
pub(super) struct SpellbookTab {
    /// The document the list was drawn into: a new one is drawn afresh.
    pub(super) document: Option<Entity>,
    pub(super) drawn_in: Option<Entity>,
    pub(super) listed: Vec<(BookSpell, u32)>,
    pub(super) asking: Option<Spell>,
    /// The question as last shown.
    pub(super) shown: Option<Spell>,
    /// How many times the list was drawn, so Scribe is greyed again on new rows.
    pub(super) drawn: u32,
}

#[cfg(test)]
mod tests;
