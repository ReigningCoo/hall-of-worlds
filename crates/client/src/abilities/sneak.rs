//! Sneak and Search, toggles: pressed on the bar each is asked for at once (no
//! target, no waiting its turn), and the server says whether it is on.

use bevy::prelude::*;
use shared::protocol::ServerMessage;

use crate::common::{Searching, Sneaking};
use crate::connection::FromServer;

/// Keeps `common::Sneaking` and `common::Searching` as the server says: off
/// on joining, as they aren't kept.
pub(super) fn take_sneaking(
    mut from_server: MessageReader<FromServer>,
    mut sneaking: ResMut<Sneaking>,
    mut searching: ResMut<Searching>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Sneaking(None, on) => sneaking.set_if_neq(Sneaking(*on)),
            ServerMessage::Searching(on) => searching.set_if_neq(Searching(*on)),
            ServerMessage::Welcome { .. } => {
                searching.set_if_neq(Searching(false));
                sneaking.set_if_neq(Sneaking(false))
            }
            _ => false,
        };
    }
}
