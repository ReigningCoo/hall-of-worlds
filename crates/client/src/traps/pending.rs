//! An ask about a trap waiting for the player to be within reach: sent at
//! once if they are, else they walk beside its cell first (never onto a
//! known trap) and it is sent once they stop there. Stopping anywhere else
//! forgets it.

use bevy::prelude::*;
use shared::dungeon::Level;
use shared::protocol::ClientMessage;
use shared::trap::TrapAsk;

use super::disarm::in_reach;
use super::known::KnownTraps;
use crate::common::MapPosition;
use crate::connection::ToServer;
use crate::player::{Player, PlayerMoving, TravelTo};

/// Frames to wait for a journey asked for to begin before giving up.
const START_FRAMES: u8 = 30;

/// The ask waiting, with the cell it must be within reach of.
#[derive(Resource, Default, Debug)]
pub(super) struct Pending(Option<Waiting>);

#[derive(Debug)]
struct Waiting {
    near: (i64, i64),
    ask: TrapAsk,
    /// Whether the walk there has begun.
    walked: bool,
    frames: u8,
}

/// What asking needs: where the player is, the level, known traps, and
/// where travel and asks go.
pub(super) type Asking<'w> = (
    ResMut<'w, Pending>,
    MessageWriter<'w, ToServer>,
    MessageWriter<'w, TravelTo>,
);

impl Pending {
    /// Asks `ask` about cell `near`: now, or after walking beside it.
    pub(super) fn ask(
        (pending, to_server, travel): &mut Asking,
        ask: TrapAsk,
        near: (i64, i64),
        (player, level, known): ((i64, i64), &Level, &KnownTraps),
    ) {
        if in_reach(near, player) {
            to_server.write(ToServer(ClientMessage::Trap(ask)));
            pending.0 = None;
            return;
        }
        let Some((x, y)) = beside(near, player, level, known) else {
            return;
        };
        travel.write(TravelTo { x, y });
        pending.0 = Some(Waiting {
            near,
            ask,
            walked: false,
            frames: 0,
        });
    }
}

/// The open cell beside `near` (or `near` itself, when no trap is known
/// there and it is open) nearest `player`.
fn beside(
    near: (i64, i64),
    player: (i64, i64),
    level: &Level,
    known: &KnownTraps,
) -> Option<(i64, i64)> {
    let cells = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (near.0 + dx, near.1 + dy)));
    cells
        .filter(|&(x, y)| level.is_walkable(x, y) && known.at(x, y).is_none())
        .min_by_key(|&(x, y)| (x - player.0).abs().max((y - player.1).abs()))
}

/// Sends the waiting ask once the player has stopped within reach.
pub(super) fn send_pending(
    mut pending: ResMut<Pending>,
    moving: Res<PlayerMoving>,
    player: Single<&MapPosition, With<Player>>,
    mut to_server: MessageWriter<ToServer>,
) {
    let Some(waiting) = pending.0.as_mut() else {
        return;
    };
    if moving.is_moving() {
        waiting.walked = true;
        return;
    }
    waiting.frames = waiting.frames.saturating_add(1);
    if in_reach(waiting.near, (player.x, player.y)) {
        to_server.write(ToServer(ClientMessage::Trap(waiting.ask)));
        pending.0 = None;
    } else if waiting.walked || waiting.frames > START_FRAMES {
        pending.0 = None;
    }
}
