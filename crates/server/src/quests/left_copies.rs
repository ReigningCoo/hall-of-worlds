//! Copies of quests' dungeons nobody will come back to: a deleted character's,
//! and any still saved whose quest has ended, such as one kept for a group
//! mate inside when the server stopped.

use bevy::prelude::*;

use super::dungeon::site_of;
use super::dungeon_share::forget;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::{SiteId, Storage};

/// As the world `storage` is for opens: removes every saved copy whose
/// character has gone or no longer has its quest. One whose character can't
/// be read is kept.
pub(crate) fn clear_left_copies(storage: &Storage) {
    let copies = match storage.quest_copies() {
        Ok(copies) => copies,
        Err(error) => {
            warn!("Quests' dungeons left behind can't be looked for: {error}");
            return;
        }
    };
    for site in copies {
        if let SiteId::Quest { character, quest } = site
            && !storage.may_have_quest(&character, &quest)
        {
            info!("Removing {site:?}, whose quest has ended");
            storage.remove_site(site);
        }
    }
}

/// The client's character is being deleted: their copies in `world` go (once
/// any group mate inside has left). Those saved in other worlds go with their
/// save (`Storage::remove_character`).
pub(crate) fn forget_copies(client: &Client, world: &mut ServerWorld) {
    let dungeons = client.character.quests.dungeons.keys();
    let copies: Vec<SiteId> = dungeons.filter_map(|&id| site_of(client, id)).collect();
    for site in copies {
        forget(world, site);
    }
}

#[cfg(test)]
mod tests;
