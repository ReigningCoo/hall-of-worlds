//! A client leaving the game, or its character: disconnecting it, forgetting
//! a character being deleted, and stopping anyone playing one deleted from
//! another connection.

use bevy::prelude::*;
use shared::difficulty::Difficulty;
use shared::protocol::ServerMessage;

use super::{Client, Phase};
use crate::accounts::Accounts;
use crate::{ServerWorld, ServerWorlds, sites};

impl Client {
    /// Forgets everything about its character but the connection: for one being
    /// deleted, before another is made. Nothing is saved.
    pub(super) fn forget_character(&mut self) {
        // The link moves to the fresh client; a spare one stands in meanwhile.
        let (_, spare) = shared::protocol::local_pair();
        let link = std::mem::replace(&mut self.link, spare);
        let fresh = Client::new(link, None);
        let kept = (self.host, self.account, self.world, self.makes_characters);
        *self = Client {
            role: std::mem::take(&mut self.role),
            // Still to be checked on the server's Discord, and any login begun.
            discord: std::mem::take(&mut self.discord),
            login: std::mem::take(&mut self.login),
            host: kept.0,
            account: kept.1,
            world: kept.2,
            makes_characters: kept.3,
            // Goes on: the client counts the maps it has been told of over
            // the whole connection, and its moves say which they are on.
            map: self.map,
            // The player's default for a new one, never Ironman.
            difficulty: self.difficulty.map(Difficulty::for_existing),
            ..fresh
        };
    }

    /// Disconnects it: the player leaves their level, and the character is
    /// saved.
    pub(crate) fn disconnect(&mut self, world: &mut ServerWorld) {
        self.gone = true;
        // Saved at this tick even if nothing else has changed, for a deadly
        // poison to wait from (`wait_poisons`).
        self.unsaved |= self.sheet.deadly_poisoned();
        // Coins its companions were bringing are saved with it.
        crate::companions::all_coins_back(self, world);
        sites::leave(self, world);
        self.save(world);
        sites::close_own_room(self, world);
        world.save_sites();
        // Others too this tick: what they took or put down is in those sites.
        world.save_soon = true;
    }
}

/// Disconnects anyone playing a character just deleted by its player from
/// another connection, saving nothing of it.
pub(super) fn drop_deleted(
    clients: &mut [Client],
    worlds: &mut ServerWorlds,
    accounts: &mut Accounts,
) {
    for deleted in std::mem::take(&mut accounts.deleted) {
        let playing = clients.iter_mut().filter(|client| {
            !client.gone && client.phase == Phase::Playing && client.character_id == Some(deleted)
        });
        for client in playing {
            info!("{} was deleted while being played", client.in_log());
            client.link.send(&ServerMessage::Refused(
                "this character has been deleted".into(),
            ));
            // Only someone `Playing` is saved.
            client.phase = Phase::Choosing;
            client.disconnect(worlds.of(client.world));
        }
    }
}
