//! Keeps what the server says the player's Astrolabe is set to.

use bevy::prelude::*;
use shared::protocol::{GateNews, ServerMessage};

use crate::common::Astrolabe;
use crate::connection::FromServer;

pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut astrolabe: ResMut<Astrolabe>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            // Told anew after it, perhaps as another character.
            ServerMessage::Welcome { .. } => {
                astrolabe.set_if_neq(Astrolabe::default());
            }
            &ServerMessage::Gates(GateNews::Astrolabe(chosen)) => {
                astrolabe.set_if_neq(Astrolabe::at(chosen));
            }
            &ServerMessage::Gates(GateNews::NoGate(code)) => {
                astrolabe.set_if_neq(Astrolabe {
                    code: Some(code),
                    gate: None,
                });
            }
            _ => {}
        }
    }
}
