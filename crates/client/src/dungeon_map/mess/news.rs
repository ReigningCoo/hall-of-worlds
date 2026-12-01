//! The server's mess marks for the player's floor, forgotten on going to
//! another map.

use bevy::prelude::*;
use shared::inn::MessMark;
use shared::protocol::ServerMessage;

use crate::connection::FromServer;

/// The mess marks on the player's floor, and whether they have changed since
/// they were drawn.
#[derive(Resource, Default)]
pub(crate) struct InnMess {
    pub(super) marks: Vec<MessMark>,
    pub(super) changed: bool,
}

pub(crate) fn take_mess(mut from_server: MessageReader<FromServer>, mut mess: ResMut<InnMess>) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::InnMess(marks) => {
                mess.marks = marks.clone();
                mess.changed = true;
            }
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel { .. }
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. } => {
                mess.marks.clear();
                mess.changed = true;
            }
            _ => {}
        }
    }
}
