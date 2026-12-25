//! Keeps what the server says of dark gates (`common::BrokenGates`,
//! `OwnEndgame`), and answers the debug API with it.

use bevy::prelude::*;
use shared::protocol::{GateNews, ServerMessage};

use super::looks::BrokenLooks;
use crate::common::{BrokenGates, OwnEndgame};
use crate::connection::FromServer;

pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut broken: ResMut<BrokenGates>,
    mut own: ResMut<OwnEndgame>,
    mut looks: ResMut<BrokenLooks>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            // Told anew after it, by what may be another server.
            ServerMessage::Welcome { .. } => {
                broken.set_if_neq(BrokenGates::default());
                // Forgotten, not restored before the player's eyes.
                looks.0.clear();
            }
            ServerMessage::Gates(GateNews::Near(near)) => {
                broken.0 = near.iter().map(|gate| (gate.place, *gate)).collect();
            }
            &ServerMessage::Gates(GateNews::Own {
                runes, won, past, ..
            }) => {
                own.set_if_neq(OwnEndgame { runes, won, past });
            }
            _ => {}
        }
    }
}

/// `client.gates`: the broken gates near as the client has been told them,
/// the runes known and whether the character has won.
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
pub(super) fn gates(
    _: In<Option<server::debug_api::Value>>,
    broken: Res<BrokenGates>,
    own: Res<OwnEndgame>,
) -> server::debug_api::BrpResult {
    let near: Vec<_> = broken.0.values().collect();
    Ok(server::debug_api::json!({
        "near": near,
        "runes": own.runes.iter().collect::<Vec<u8>>(),
        "won": own.won,
        "past_dark_gates": own.past,
    }))
}

#[cfg(test)]
mod tests;
