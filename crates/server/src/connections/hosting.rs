//! What only an embedded server opened to others (`network::online`) asks of
//! `Connections`: the host's request, telling them, and sending the others
//! away; disconnecting everyone when a networked server stops; and its
//! player counts.

use shared::protocol::ServerMessage;

use super::{Connections, Phase};
use crate::ServerWorlds;

impl Connections {
    /// Players in the game now, and characters on the server in all (for
    /// `/_stats`).
    pub(crate) fn player_counts(&self) -> (usize, usize) {
        let online = self.clients.iter();
        let online = online.filter(|client| client.phase == Phase::Playing);
        (online.count(), self.accounts.names_taken())
    }

    /// What the host has asked of opening the server to others, if anything.
    pub(crate) fn take_online_request(
        &mut self,
    ) -> Option<Option<shared::protocol::OnlineSettings>> {
        let host = self.clients.iter_mut().find(|client| client.host)?;
        host.asked_online.take()
    }

    /// Tells the host (the embedded server's own player), if connected.
    pub(crate) fn tell_host(&self, message: &ServerMessage) {
        for client in self
            .clients
            .iter()
            .filter(|client| client.host && !client.gone)
        {
            client.link.send(message);
        }
    }

    /// Tells everyone but the host this, and disconnects them, saving them
    /// (the server is closing to others).
    pub(crate) fn send_others_away(&mut self, worlds: &mut ServerWorlds, message: &ServerMessage) {
        for client in self.clients.iter_mut().filter(|client| !client.host) {
            client.link.send(message);
            client.disconnect(worlds.of(client.world));
        }
        self.clients.retain(|client| !client.gone);
    }

    /// Disconnects everyone, saving them (the server is stopping).
    pub(crate) fn disconnect_all(&mut self, worlds: &mut ServerWorlds) {
        for client in &mut self.clients {
            client.disconnect(worlds.of(client.world));
        }
        self.clients.clear();
    }
}
