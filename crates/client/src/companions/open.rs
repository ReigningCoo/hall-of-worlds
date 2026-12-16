//! Opening and closing the Companions panel: `OpenCompanionsPanel` (the
//! Group panel's Companions button, the menu of choices) opens it, or raises
//! it if open; its close button and leaving the game close it.

use bevy::prelude::*;

use super::markup::PANEL;
use super::state::CompanionsPanel;
use crate::common::companions::OpenCompanionsPanel;
use crate::common::{GameView, Session};
use crate::dom::{Dom, UiEvent, UiValue, document, top_strip};
use crate::widgets::UiId;

pub(super) fn open_panel(
    mut asked: MessageReader<OpenCompanionsPanel>,
    view: Res<State<GameView>>,
    mut panel: ResMut<CompanionsPanel>,
    mut dom: Dom,
    mut commands: Commands,
) {
    if asked.read().count() == 0 || *view.get() == GameView::Connecting {
        return;
    }
    if panel.is_open() {
        dom.raise("companions/panel");
        return;
    }
    let document = commands.spawn(document(&PANEL)).insert(top_strip()).id();
    *panel = CompanionsPanel {
        document: Some(document),
        dirty: true,
        ..default()
    };
}

/// Forgets the panel once its close button has closed it, and closes it on
/// leaving the game.
pub(super) fn notice_closed(
    mut events: MessageReader<UiEvent>,
    mut commands: Commands,
    mut panel: ResMut<CompanionsPanel>,
    session: Res<Session>,
) {
    let id = UiId::new("companions", "panel");
    let closed = events
        .read()
        .any(|e| e.id == id && e.value == UiValue::Closed);
    let Some(document) = panel.document else {
        return;
    };
    if closed || !session.is_playing() {
        commands.entity(document).despawn();
        panel.document = None;
    }
}
