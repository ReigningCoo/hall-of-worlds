//! Stopping an embedded server when its own player leaves.

use bevy::prelude::*;

use crate::connections::Connections;
use crate::{ServerName, ServerWorlds};

/// Stops an embedded server once its own player has gone (saved as they left).
/// Anyone else playing on it is saved and told that it is going offline.
pub(crate) fn exit_without_host(
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
    name: Res<ServerName>,
    mut exit: MessageWriter<AppExit>,
) {
    if connections.has_host() {
        return;
    }
    let going = shared::protocol::ServerMessage::GoingOffline(name.0.clone());
    connections.send_others_away(&mut worlds, &going);
    exit.write(AppExit::Success);
}
