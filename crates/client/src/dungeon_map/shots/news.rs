//! The server's news of shots on the player's level, kept in
//! `common::Shots`: forgotten on going to another map.

use bevy::prelude::*;
use shared::protocol::{ServerMessage, ShotNews};

use crate::common::Shots;
use crate::connection::FromServer;

pub(crate) fn take_shots(
    mut from_server: MessageReader<FromServer>,
    mut shots: ResMut<Shots>,
    time: Res<Time>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Shot(ShotNews::Flying { id, flight, item }) => {
                shots.launch(*id, *flight, (**item).clone(), now);
            }
            ServerMessage::Shot(ShotNews::Landed { id, .. }) => shots.land(*id),
            ServerMessage::Shot(ShotNews::Holds { id, on }) => shots.hold(*id, *on),
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel { .. }
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. }
            | ServerMessage::Teleported { .. } => shots.clear(),
            _ => {}
        }
    }
    if !shots.is_empty() {
        shots.forget_old(now);
    }
}
