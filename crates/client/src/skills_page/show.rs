//! Filling the tab: its document put in the page whenever the Character panel
//! makes it, and the rows copied in again when which skills are known changes
//! (a skill learned shows in its place, the open rows staying open). Values
//! between are `values`' to keep up to date, in place.

use bevy::prelude::*;
use shared::skill::SkillId;

use super::markup::{FORM, SKILLS};
use super::remember::open_skill_rows;
use super::row::fill_skill_row;
use super::rows::known_rows;
use crate::character::CharacterSheet;
use crate::common::{CurrentCharacter, Preferences, SkillsPage};
use crate::dom::{Dom, document_in};

/// The tab's document, if the Character panel is open, and which skills it
/// lists.
#[derive(Resource, Default)]
pub(super) struct SkillsTab {
    document: Option<Entity>,
    drawn_in: Option<Entity>,
    listed: Vec<SkillId>,
    /// Each row's value as shown, in hundredths.
    pub(super) values: Vec<(SkillId, u32)>,
}

impl SkillsTab {
    /// Whether the tab's document is there and filled.
    pub(super) fn is_filled(&self, entities: &Query<()>) -> bool {
        self.document
            .is_some_and(|document| entities.contains(document) && self.drawn_in == Some(document))
    }
}

/// Puts the tab's document in each new Skills page.
pub(super) fn spawn_tab(
    pages: Query<Entity, Added<SkillsPage>>,
    mut tab: ResMut<SkillsTab>,
    mut commands: Commands,
) {
    for page in &pages {
        tab.document = Some(commands.spawn(document_in(&SKILLS, page)).id());
    }
}

/// Lists the known skills, again whenever which are known changes, or into a
/// new document. Nothing while the Character panel, and so the page, is
/// closed.
pub(super) fn show_rows(
    mut tab: ResMut<SkillsTab>,
    sheet: Res<CharacterSheet>,
    (current, preferences): (Res<CurrentCharacter>, Res<Preferences>),
    entities: Query<()>,
    mut dom: Dom,
) {
    let Some(document) = tab.document.filter(|document| entities.contains(*document)) else {
        return;
    };
    let skills = &sheet.0.skills;
    let known: Vec<SkillId> = skills.known().map(|(id, _)| id).collect();
    if tab.drawn_in == Some(document) && tab.listed == known {
        return;
    }
    let open = open_skill_rows(&preferences, &current, "");
    dom.empty(&format!("{FORM}/list"));
    dom.set_flag(&format!("{FORM}/empty"), "hidden", !known.is_empty());
    let mut values = Vec::with_capacity(known.len());
    for row in known_rows(skills) {
        let value = skills.value(row.id);
        let open = open.iter().any(|path| path == row.id.path());
        fill_skill_row(&mut dom, FORM, &row, Some(value), open);
        values.push((row.id, value));
    }
    tab.listed = known;
    tab.values = values;
    tab.drawn_in = Some(document);
}
