//! Opening and closing the Group panel: its key (G) or its button opens or
//! closes it, and so does its close button; chat's `/group`
//! (`common::OpenGroupPanel`) opens it, or raises it if open; leaving the game
//! closes it.

use bevy::prelude::*;

use super::button::GroupButton;
use super::markup::PANEL;
use super::state::GroupPanel;
use crate::common::{Action, GameView, OpenGroupPanel, Preferences, Session};
use crate::dom::{Dom, UiEvent, UiValue, document, top_strip};
use crate::widgets::{ButtonPressed, UiId};

#[allow(clippy::too_many_arguments)]
pub(super) fn toggle_panel(
    mut pressed: MessageReader<ButtonPressed>,
    mut asked: MessageReader<OpenGroupPanel>,
    button: Query<(), With<GroupButton>>,
    (keys, preferences): (Res<ButtonInput<KeyCode>>, Res<Preferences>),
    view: Res<State<GameView>>,
    mut panel: ResMut<GroupPanel>,
    mut dom: Dom,
    mut commands: Commands,
) {
    let by_button = pressed.read().any(|press| button.contains(press.0));
    let by_key = preferences.controls.just_pressed(&keys, Action::Group);
    let by_chat = asked.read().count() > 0;
    if *view.get() == GameView::Connecting {
        return;
    }
    if by_chat && panel.is_open() {
        dom.raise("group/panel");
        return;
    }
    if !(by_button || by_key || by_chat) {
        return;
    }
    if let Some(document) = panel.document.take() {
        commands.entity(document).despawn();
        return;
    }
    let document = commands.spawn(document(&PANEL)).insert(top_strip()).id();
    *panel = GroupPanel {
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
    mut panel: ResMut<GroupPanel>,
    session: Res<Session>,
) {
    let closed =
        |event: &UiEvent| event.id == UiId::new("group", "panel") && event.value == UiValue::Closed;
    let closed = events.read().filter(|event| closed(event)).count() > 0;
    let Some(document) = panel.document else {
        return;
    };
    if closed || !session.is_playing() {
        // The rest of the document goes with its panel.
        commands.entity(document).despawn();
        panel.document = None;
    }
}
