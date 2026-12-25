//! Closing the panel: Esc, its close button, walking away or being moved
//! elsewhere. The server is told each time, as an address that is no gate's
//! goes then (it finds the player gone from the Astrolabe by itself too).

use bevy::prelude::*;
use shared::astrolabe::AstrolabeAsk;
use shared::protocol::ClientMessage;

use super::state::Panel;
use crate::common::{Astrolabe, CurrentDungeon, GameView, SpotPosition};
use crate::connection::ToServer;
use crate::dom::{UiEvent, UiValue};
use crate::player::Player;

/// Esc closes the panel rather than opening the system menu.
pub(super) fn close_on_escape(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    (mut panel, mut astrolabe): (ResMut<Panel>, ResMut<Astrolabe>),
    nodes: Query<(), With<Node>>,
    mut to_server: MessageWriter<ToServer>,
    mut commands: Commands,
) {
    let open = (panel.0.as_ref()).is_some_and(|open| nodes.contains(open.document));
    if open && keys.clear_just_pressed(KeyCode::Escape) {
        astrolabe.answers = false;
        close(&mut panel, &mut to_server, &mut commands);
    }
}

pub(super) fn close_when_left(
    mut events: MessageReader<UiEvent>,
    (view, dungeon): (Res<State<GameView>>, Res<CurrentDungeon>),
    player: Single<&SpotPosition, With<Player>>,
    (mut panel, mut astrolabe): (ResMut<Panel>, ResMut<Astrolabe>),
    mut to_server: MessageWriter<ToServer>,
    mut commands: Commands,
) {
    let closed = (events.read())
        .any(|event| event.id.parts() == ("astrolabe", "panel") && event.value == UiValue::Closed);
    if panel.0.is_none() && !astrolabe.answers {
        return;
    }
    let there = *view.get() == GameView::Dungeon && Astrolabe::in_reach(&dungeon, player.0);
    // Whatever answered is gone once they turn from it.
    if closed || !there {
        astrolabe.answers = false;
        close(&mut panel, &mut to_server, &mut commands);
    }
}

fn close(panel: &mut Panel, to_server: &mut MessageWriter<ToServer>, commands: &mut Commands) {
    if let Some(open) = panel.0.take() {
        commands.entity(open.document).try_despawn();
        to_server.write(ToServer(ClientMessage::Astrolabe(AstrolabeAsk::Close)));
    }
}
