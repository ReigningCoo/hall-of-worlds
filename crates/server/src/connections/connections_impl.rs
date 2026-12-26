//! The server's `Connections`: adding clients to them, asking about them, and
//! sending all but the host away.

use bevy::prelude::Resource;
use shared::protocol::{CharacterId, ServerLink, ServerMessage};

mod arena_view;

use super::{Client, chat, group};
use crate::ServerWorlds;
use crate::accounts::Accounts;

/// The clients connected to this server, the accounts they log in to, items shown in chat, groups.
#[derive(Resource, Default)]
pub struct Connections {
    pub(super) clients: Vec<Client>,
    pub(super) accounts: Accounts,
    pub(super) chat_items: chat::ChatItems,
    pub(super) groups: group::Groups,
}

impl Connections {
    pub(crate) fn new(accounts: Accounts) -> Self {
        Self {
            clients: Vec::new(),
            accounts,
            chat_items: Default::default(),
            groups: Default::default(),
        }
    }

    /// A newly connected client, which must log in.
    pub fn add(&mut self, link: ServerLink) {
        self.clients.push(Client::new(link, None));
    }

    /// A newly connected client that needs no login, playing this character:
    /// the embedded server's one player.
    pub fn add_playing(&mut self, link: ServerLink, character: CharacterId) {
        self.clients.push(Client::new(link, Some(character)));
    }

    /// The embedded server's own player, already logged in to their account,
    /// to choose a character. Refused if saves can't be reached, as anyone else
    /// would be.
    pub fn add_single_player(&mut self, link: ServerLink) {
        match self.accounts.single_player() {
            Ok(account) => self.clients.push(Client::host(link, account)),
            Err(error) => {
                let mut client = Client::new(link, None);
                client.refuse_for_saves(&error);
                client.gone = true;
                self.clients.push(client);
            }
        }
    }

    /// Whether the embedded server's own player is still here.
    pub(crate) fn has_host(&self) -> bool {
        self.clients.iter().any(|client| client.host)
    }

    /// Tells everyone but the host this, and disconnects them, saving them
    /// (the server is closing to others).
    pub(crate) fn send_others_away(&mut self, worlds: &mut ServerWorlds, message: &ServerMessage) {
        for client in self.clients.iter_mut().filter(|client| !client.host) {
            client.link.send(message);
            client.disconnect(worlds.of(client.world));
        }
        super::combat::let_go_of_gone(&mut self.clients, worlds);
        self.clients.retain(|client| !client.gone);
    }

    /// Everyone connected, to change.
    pub(crate) fn clients_mut(&mut self) -> &mut [Client] {
        &mut self.clients
    }

    /// Everyone connected, for the debug API.
    #[cfg(feature = "debug-api")]
    pub(crate) fn clients(&self) -> &[Client] {
        &self.clients
    }
}
