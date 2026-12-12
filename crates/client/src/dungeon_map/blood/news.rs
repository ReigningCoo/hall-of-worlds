//! The server's blood spots near the player on their level, forgotten on
//! going to another map.

use bevy::prelude::*;
use shared::blood::BloodSpot;
use shared::protocol::ServerMessage;

use crate::connection::FromServer;

/// The blood spots near the player, and whether they have changed since they
/// were drawn.
#[derive(Resource, Default)]
pub(super) struct BloodSpots {
    pub(super) spots: Vec<BloodSpot>,
    pub(super) changed: bool,
}

pub(super) fn take_blood(
    mut from_server: MessageReader<FromServer>,
    mut blood: ResMut<BloodSpots>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Blood(spots) => {
                blood.spots = spots.clone();
                blood.changed = true;
            }
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel { .. }
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. } => {
                blood.spots.clear();
                blood.changed = true;
            }
            _ => {}
        }
    }
}
