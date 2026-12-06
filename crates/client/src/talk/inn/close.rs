//! Closing inn panels: Esc, their close button, the player walking well
//! away from where it opened, the folk gone from sight (another level
//! too), or leaving the map. The folk wandering off doesn't close it:
//! Accept and Complete walk back up to them.

use bevy::prelude::*;

use super::state::{Asking, InnTalks};
use crate::common::{GameView, Other, SpotPosition};
use crate::dom::{UiEvent, UiValue};
use crate::player::Player;

/// How far (cells, any way) the player may walk from where a panel opened
/// before it closes.
const STAYS_CELLS: i64 = 4;

/// Esc closes the inn panel opened last rather than opening the system
/// menu (door panels' own Esc runs after, for theirs).
pub(in crate::talk) fn close_inn_on_escape(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut open: ResMut<InnTalks>,
    nodes: Query<(), With<Node>>,
    mut commands: Commands,
) {
    open.0.retain(|talk| nodes.contains(talk.panel));
    if !open.0.is_empty()
        && keys.clear_just_pressed(KeyCode::Escape)
        && let Some(talk) = open.0.pop()
    {
        commands.entity(talk.panel).despawn();
    }
}

/// Closes panels whose close button was pressed (`talk#<mob>/panel`), once
/// the player has walked away or their folk are gone from sight, or off the
/// map.
pub(in crate::talk) fn close_inn_when_left(
    mut events: MessageReader<UiEvent>,
    view: Res<State<GameView>>,
    player: Single<&SpotPosition, With<Player>>,
    folk: Query<&Other, Without<Player>>,
    (nodes, asking): (Query<(), With<Node>>, Res<Asking>),
    mut open: ResMut<InnTalks>,
    mut commands: Commands,
) {
    // Walking back up to them for an Accept or Complete keeps it.
    let walking_to = asking.0.as_ref().map(|pending| pending.mob);
    let on_map = *view.get() == GameView::Dungeon;
    let closed =
        |event: &&UiEvent| event.id.parts() == ("talk", "panel") && event.value == UiValue::Closed;
    let closed: Vec<_> = events.read().filter(closed).collect();
    let closed: Vec<_> = closed.iter().filter_map(|event| event.id.which()).collect();
    let (x, y) = player.0.cell();
    open.0.retain(|talk| {
        if !nodes.contains(talk.panel) {
            return false;
        }
        let seen = folk.iter().any(|other| other.id == talk.mob);
        let (ox, oy) = talk.opened_at;
        let stayed = (ox - x).abs().max((oy - y).abs()) <= STAYS_CELLS;
        let near = seen && (stayed || walking_to == Some(talk.mob));
        let stays = on_map && near && !closed.contains(&talk.mob);
        if !stays {
            commands.entity(talk.panel).despawn();
        }
        stays
    });
}
