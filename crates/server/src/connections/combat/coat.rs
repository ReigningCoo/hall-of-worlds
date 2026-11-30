//! Coating a weapon or ammunition with a paste (`ClientMessage::Coat`, ranged
//! weapons plan PR 8): by `shared::coating`'s rules, one paste of the stack
//! used up, the coating on every piece of what was coated; carried things
//! only, so it needn't wait behind steps. Told back with
//! `Inventory` either way, so a client's guess is put right.

use bevy::prelude::*;
use shared::id::Id;

use crate::connections::Client;
use crate::ids::new_id;

/// Coats `target` with one of `paste`, at once: whether the client is still
/// there.
pub(in crate::connections) fn coat(client: &mut Client, paste: Id, target: Id) -> bool {
    match client.inventory.coat(paste, target, &mut new_id) {
        Ok(coated) => {
            debug!(
                "{} coated {:?} for {} hits",
                client.in_log(),
                coated.item,
                coated.coating.hits
            );
            client.unsaved = true;
        }
        Err(why) => warn!(
            "{} refused coating {target:?} with {paste:?}: {}",
            client.in_log(),
            why.words()
        ),
    }
    client.send_inventory()
}
