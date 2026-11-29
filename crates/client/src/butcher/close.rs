//! Closing the Butcher panel: Esc, its close button, walking out of reach,
//! leaving the level, the corpse going (emptied or an hour old), or the
//! server refusing to show it.

use bevy::prelude::*;
use shared::ground::in_reach;
use shared::protocol::{ButcherNews, ServerMessage};

use super::corpses::Corpses;
use super::panel::ButcherPanel;
use crate::common::{GameView, PlayerSize, SpotPosition};
use crate::connection::FromServer;
use crate::dom::{UiEvent, UiValue};
use crate::player::Player;

/// Esc closes the panel rather than opening the system menu.
pub(super) fn close_on_escape(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut panel: ResMut<ButcherPanel>,
    nodes: Query<(), With<Node>>,
    mut commands: Commands,
) {
    let open = (panel.0.as_ref()).is_some_and(|open| nodes.contains(open.panel));
    if open && keys.clear_just_pressed(KeyCode::Escape) {
        close_panel(&mut panel, &mut commands);
    }
}

/// Closes the panel when it should no longer show.
#[allow(clippy::too_many_arguments)]
pub(super) fn close_when_left(
    mut events: MessageReader<UiEvent>,
    mut from_server: MessageReader<FromServer>,
    view: Res<State<GameView>>,
    (player, size): (Single<&SpotPosition, With<Player>>, Res<PlayerSize>),
    corpses: Res<Corpses>,
    mut panel: ResMut<ButcherPanel>,
    mut commands: Commands,
) {
    let closed = (events.read())
        .any(|event| event.id.parts() == ("butcher", "panel") && event.value == UiValue::Closed);
    // Read every frame, so an old refusal never closes a panel opened later.
    let refused: Vec<_> = (from_server.read())
        .filter_map(|FromServer(message)| match message {
            ServerMessage::Butcher(ButcherNews::Refused { corpse, slot: None }) => Some(*corpse),
            _ => None,
        })
        .collect();
    let Some(open) = &panel.0 else {
        return;
    };
    let corpse = open.corpse;
    let refused = refused.contains(&corpse);
    let on_map = *view.get() == GameView::Dungeon;
    let near = corpses
        .get(corpse)
        .is_some_and(|look| in_reach(size.0, player.0, look.at));
    if closed || refused || !on_map || !near {
        close_panel(&mut panel, &mut commands);
    }
}

/// Closes the panel, if open.
pub(super) fn close_panel(panel: &mut ButcherPanel, commands: &mut Commands) {
    if let Some(open) = panel.0.take() {
        commands.entity(open.panel).try_despawn();
    }
}
