//! Keeps `SpellCast` on whoever casts in sight, from the server's
//! `ServerMessage::Cast` (the player's own, whose `None`, and everyone's).

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{CastNews, ServerMessage};

use super::spell_cast::SpellCast;
use crate::common::Other;
use crate::connection::FromServer;
use crate::player::Player;

pub(in crate::animation) fn take_casts(
    mut commands: Commands,
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    player: Query<(Entity, Option<&SpellCast>), With<Player>>,
    others: Query<(Entity, &Other, Option<&SpellCast>)>,
) {
    let now = time.elapsed_secs();
    // Changes this frame, as several may come together.
    let mut changed: Vec<(Entity, SpellCast)> = Vec::new();
    for FromServer(message) in from_server.read() {
        let ServerMessage::Cast(who, news) = message else {
            continue;
        };
        let Some((entity, was)) = find(*who, &player, &others) else {
            continue;
        };
        let kept = (changed.iter().position(|(seen, _)| *seen == entity))
            .map(|at| changed.swap_remove(at).1);
        let mut cast = match news {
            CastNews::Begun(beats) => SpellCast::new(beats, now),
            _ => match kept.or(was) {
                Some(cast) => cast,
                None => continue,
            },
        };
        match news {
            CastNews::Begun(_) => {}
            CastNews::Beat(beat) => cast.tell(usize::from(*beat), now),
            CastNews::Over => cast.end(now),
        }
        changed.push((entity, cast));
    }
    for (entity, cast) in changed {
        commands.entity(entity).try_insert(cast);
    }
}

/// The player (`who` `None`) or the one seen with that id, and their cast.
fn find(
    who: Option<Id>,
    player: &Query<(Entity, Option<&SpellCast>), With<Player>>,
    others: &Query<(Entity, &Other, Option<&SpellCast>)>,
) -> Option<(Entity, Option<SpellCast>)> {
    match who {
        None => (player.single().ok()).map(|(entity, cast)| (entity, cast.cloned())),
        Some(id) => (others.iter())
            .find(|(_, other, _)| other.id == id)
            .map(|(entity, _, cast)| (entity, cast.cloned())),
    }
}
