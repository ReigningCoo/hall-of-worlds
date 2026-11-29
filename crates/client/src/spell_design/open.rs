//! Opening and closing the Magic panel, and its tabs: the Magic ability
//! opens it on Design or closes it (on its own: owner, 2026-11-27); P
//! (`Action::Spellbook`) opens it on Grimoire, shows Grimoire, or closes it
//! if Grimoire is on show (as the Character panel's tab keys do); so does
//! its close button; leaving the game closes it. A spell taken out of the
//! book to change (`EditSpell`, Grimoire's Edit) is put on Design, opening
//! the panel if closed. The design on it is kept for the next time.

use bevy::prelude::*;
use shared::ability::Ability;

use super::draft::Draft;
use super::markup::SPELL_DESIGN;
use super::rows::{FiltersRow, PiecesRow, StepsRow};
use super::{EditSpell, OpenSpellDesign};
use crate::common::{Action, GameView, OpenPanels, Preferences, Session, SpellsPage};
use crate::craft_panel::{BOOK, DESIGN, chosen_tab, show_tab};
use crate::dom::{Dom, UiEvent, UiValue, document, top_strip};
use crate::widgets::UiId;

/// The tabs' words.
const TABS: [&str; 2] = ["Design", "Grimoire"];

/// What was asked of the panel this frame.
type Asked<'w, 's> = (
    MessageReader<'w, 's, OpenSpellDesign>,
    MessageReader<'w, 's, EditSpell>,
);

pub(super) fn open_panel(
    (mut asked, mut edits): Asked,
    (keys, preferences, view): (
        Res<ButtonInput<KeyCode>>,
        Res<Preferences>,
        Res<State<GameView>>,
    ),
    mut draft: ResMut<Draft>,
    mut commands: Commands,
) {
    let mut toggle = asked.read().count() % 2 == 1;
    let mut tab = DESIGN;
    if let Some(EditSpell(kept)) = edits.read().last() {
        draft.load(kept.clone());
        // Opened whatever else was asked.
        toggle = !draft.is_open();
        draft.tab = DESIGN;
    }
    let playing = *view.get() != GameView::Connecting;
    if playing && preferences.controls.just_pressed(&keys, Action::Spellbook) {
        tab = BOOK;
        match (draft.is_open(), draft.tab) {
            (true, BOOK) => toggle = true,
            (true, _) => draft.tab = BOOK,
            (false, _) => toggle = true,
        }
    }
    if !toggle {
        return;
    }
    if let Some(document) = draft.document.take() {
        commands.entity(document).despawn();
        return;
    }
    draft.tab = tab;
    let document = commands
        .spawn(document(&SPELL_DESIGN))
        .insert(top_strip())
        .id();
    draft.document = Some(document);
}

/// Marks the built canvases: Grimoire's page is the spellbook's
/// (`common::SpellsPage`, which `abilities` fills).
pub(super) fn bind_panel(mut commands: Commands, new: Query<(Entity, &UiId), Added<UiId>>) {
    for (entity, id) in &new {
        let ("spell_design", name) = id.parts() else {
            continue;
        };
        match name {
            "pieces" => commands.entity(entity).insert(PiecesRow),
            "filters" => commands.entity(entity).insert(FiltersRow),
            "steps" => commands.entity(entity).insert(StepsRow),
            "book_page" => commands.entity(entity).insert(SpellsPage),
            _ => continue,
        };
    }
}

/// A tab chosen.
pub(super) fn answer_tabs(mut events: MessageReader<UiEvent>, mut draft: ResMut<Draft>) {
    for event in events.read() {
        if let Some(tab) = chosen_tab(event, "spell_design")
            && draft.tab != tab
        {
            draft.tab = tab;
        }
    }
}

/// Shows the tab chosen, on opening and when it changes.
pub(super) fn show_tabs(
    draft: Res<Draft>,
    mut dom: Dom,
    mut shown: Local<Option<(Entity, usize)>>,
) {
    let Some(document) = draft.document else {
        *shown = None;
        return;
    };
    if *shown != Some((document, draft.tab)) {
        show_tab(&mut dom, "spell_design", TABS, draft.tab);
        *shown = Some((document, draft.tab));
    }
}

/// Forgets the panel once its close button has closed it, and closes it on
/// leaving the game.
pub(super) fn notice_closed(
    mut events: MessageReader<UiEvent>,
    mut draft: ResMut<Draft>,
    session: Res<Session>,
    mut commands: Commands,
) {
    let closed = (events.read()).any(|event| {
        event.id == UiId::new("spell_design", "panel") && event.value == UiValue::Closed
    });
    let Some(document) = draft.document else {
        return;
    };
    if closed || !session.is_playing() {
        commands.entity(document).despawn();
        draft.document = None;
    }
}

/// Says whether the panel is open, for Magic's look on the action bar and the
/// Abilities page.
pub(super) fn tell_open(draft: Res<Draft>, mut panels: ResMut<OpenPanels>) {
    OpenPanels::tell(&mut panels, Ability::Magic, draft.document.is_some());
}
