//! Keeps `Doing` on whoever the server says is busy (`ServerMessage::Busy`):
//! the player (`None`) or anyone in sight.

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::ServerMessage;

use super::Activity;
use super::pick_up::echoed;
use crate::common::Other;
use crate::connection::FromServer;
use crate::player::Player;

/// What a creature is busy at outside abilities, from `started` until
/// `until`, in seconds of the app's clock.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(in crate::animation) struct Doing {
    pub activity: Activity,
    pub started: f32,
    pub until: f32,
}

pub(in crate::animation) fn take_busy(
    mut commands: Commands,
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    player: Query<(Entity, Option<&Doing>), With<Player>>,
    others: Query<(Entity, &Other)>,
) {
    let now = time.elapsed_secs();
    for FromServer(message) in from_server.read() {
        let ServerMessage::Busy(who, busy, ticks) = *message else {
            continue;
        };
        let activity = Activity::of_busy(busy);
        let found = match who {
            // The player's own crouch is already shown (`pick_up.rs`).
            None => (player.single().ok())
                .filter(|(_, doing)| !echoed(*doing, activity, now))
                .map(|(entity, _)| entity),
            Some(id) => (others.iter())
                .find(|(_, other)| other.id == id)
                .map(|(entity, _)| entity),
        };
        let Some(entity) = found else {
            continue;
        };
        let seconds = (f64::from(ticks) / ACTION_TICKS_PER_SECOND) as f32;
        commands.entity(entity).try_insert(Doing {
            activity,
            started: now,
            until: now + seconds,
        });
    }
}
