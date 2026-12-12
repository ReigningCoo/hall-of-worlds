//! The player's own crouch on taking something off the ground, shown as it is
//! asked rather than when the server's `Busy::PickUp` comes back, which then
//! leaves it be (`doing.rs`).

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::{Busy, ClientMessage};

use super::{Activity, Doing};
use crate::connection::ToServer;
use crate::player::Player;

/// Whether a message to the server takes something off the ground.
fn picks_up(message: &ClientMessage) -> bool {
    matches!(
        message,
        ClientMessage::TakeFromGround { .. }
            | ClientMessage::StackFromGround { .. }
            | ClientMessage::WearFromGround { .. }
            | ClientMessage::BinFromGround { .. }
    )
}

/// Starts the crouch on the player when they ask to take from the ground.
pub(in crate::animation) fn pick_up_at_once(
    mut commands: Commands,
    mut to_server: MessageReader<ToServer>,
    time: Res<Time>,
    player: Query<Entity, With<Player>>,
) {
    if !to_server.read().any(|ToServer(message)| picks_up(message)) {
        return;
    }
    let Ok(entity) = player.single() else {
        return;
    };
    let now = time.elapsed_secs();
    let seconds = (f64::from(Busy::PICK_UP_TICKS) / ACTION_TICKS_PER_SECOND) as f32;
    commands.entity(entity).try_insert(Doing {
        activity: Activity::PickUp,
        started: now,
        until: now + seconds,
    });
}

/// Whether the server's word that the player is busy at `activity` is only
/// the echo of what they already show (a crouch begun moments ago).
pub(super) fn echoed(doing: Option<&Doing>, activity: Activity, now: f32) -> bool {
    doing.is_some_and(|doing| {
        doing.activity == activity && activity == Activity::PickUp && now - doing.started < 1.0
    })
}
