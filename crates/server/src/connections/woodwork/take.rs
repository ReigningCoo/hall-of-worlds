//! Taking what a woodworking run uses (`woodwork.rs`, woodwork plan PR 3):
//! a piece named by the order, carried or lying in reach, whole or with
//! the rest of it kept where it was.

use shared::id::Id;
use shared::item::Item;

use crate::ServerWorld;
use crate::connections::Client;
use crate::ground::{replace_lying, take_lying};
use crate::ids::new_id;

/// Takes the whole of piece `id`: carried, else lying in reach.
pub(super) fn take_piece(client: &mut Client, world: &mut ServerWorld, id: Id) -> Option<Item> {
    if client.inventory.carried_piece(id).is_some() {
        return client.inventory.take_one(id, &mut new_id);
    }
    let taken = take_lying(client, world, id).ok();
    client.ground_told.again |= taken.is_some();
    taken
}

/// Puts `left`, what is left of a piece, back where it was: carried, else
/// lying in reach.
pub(super) fn keep_rest(client: &mut Client, world: &mut ServerWorld, left: Item) {
    if client.inventory.carried_piece(left.id).is_some() {
        client.inventory.replace_carried(left);
        return;
    }
    replace_lying(client, world, left);
    client.ground_told.again = true;
}
