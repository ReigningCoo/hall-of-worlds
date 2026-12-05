//! Salting carried meat or a raw hide (`ClientMessage::Salt`, durability plan
//! PR 2): by `shared::durability`'s rules, Salt from the stack used by the
//! piece's weight, the piece salted (meat keeping ten times as long, a hide
//! no longer rotting). Carried things only, so it needn't wait behind steps.
//! Told back with `Inventory` either way, so a client's guess is put right.

use bevy::prelude::*;
use shared::id::Id;

use crate::connections::Client;
use crate::ids::new_id;

/// Salts `target` with Salt from `salt`, at once: whether the client is
/// still there.
pub(in crate::connections) fn salt(client: &mut Client, salt: Id, target: Id) -> bool {
    match client.inventory.salt(salt, target, &mut new_id) {
        Ok(used) => {
            debug!("{} salted {target:?} with {used} salt", client.in_log());
            client.unsaved = true;
        }
        Err(why) => warn!(
            "{} refused salting {target:?} with {salt:?}: {}",
            client.in_log(),
            why.words()
        ),
    }
    client.send_inventory()
}
