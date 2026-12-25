//! Waking in their own bed at The Way Inn after dying (`common::Abed`): in it
//! from when the server has them there until the requester's OK is pressed,
//! then getting up, at once with Reduce Motion or as soon as they walk off.

use bevy::prelude::*;
use shared::inn::own_bed_by;
use shared::protocol::{LevelKind, ServerMessage};

use super::Killed;
use crate::common::{Abed, MapPosition, Preferences};
use crate::connection::FromServer;
use crate::player::Player;

/// How long getting up takes, in seconds.
const GETS_UP_IN: f32 = 2.0;
/// How long the rest of it takes once they walk off.
const HURRIES_IN: f32 = 0.25;

/// Puts the player to bed as they arrive beside their own after dying, and out
/// of it on any other map.
pub(in crate::vitals) fn put_to_bed(
    mut from_server: MessageReader<FromServer>,
    player: Single<Entity, With<Player>>,
    mut died: Local<bool>,
    mut commands: Commands,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Killed { permanent } => *died = !permanent,
            ServerMessage::EnterLevel(info) => {
                let bed = (std::mem::take(&mut *died) && info.kind == LevelKind::Inn)
                    .then(|| own_bed_by(info.index, info.arrival.cell()))
                    .flatten();
                match bed {
                    Some(bed) => commands.entity(*player).insert(Abed { bed, risen: 0.0 }),
                    None => commands.entity(*player).remove::<Abed>(),
                };
            }
            ServerMessage::OnWorldMap { .. }
            | ServerMessage::EnterHall { .. }
            | ServerMessage::Welcome { .. } => {
                *died = false;
                commands.entity(*player).remove::<Abed>();
            }
            _ => {}
        }
    }
}

/// Gets them up once the requester is closed.
pub(in crate::vitals) fn get_up(
    killed: Res<Killed>,
    preferences: Res<Preferences>,
    time: Res<Time>,
    mut player: Query<(Entity, &mut Abed, Option<&MapPosition>)>,
    mut woke_at: Local<Option<(i64, i64)>>,
    mut commands: Commands,
) {
    let Ok((entity, mut abed, at)) = player.single_mut() else {
        *woke_at = None;
        return;
    };
    if killed.is_open() {
        *woke_at = None;
        return;
    }
    let at = at.map(|at| (at.x, at.y));
    let from = *woke_at.get_or_insert(at.unwrap_or_default());
    let takes = match at == Some(from) {
        true => GETS_UP_IN,
        false => HURRIES_IN,
    };
    abed.risen += time.delta_secs() / takes;
    if abed.risen >= 1.0 || preferences.graphics.reduce_motion {
        commands.entity(entity).remove::<Abed>();
    }
}

#[cfg(test)]
mod tests;
