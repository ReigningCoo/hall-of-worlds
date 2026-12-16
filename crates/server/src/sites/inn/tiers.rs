//! The own rooms a character has bought (companions plan PR 6,
//! `InnState::tiers`): the door of a tier they have opens for them as if
//! they carried its key, and locks itself again whoever shuts it; and
//! nobody steps into an own room of a tier they haven't, even through a
//! door someone else left open (`moves.rs` asks `barred`).

use shared::inn::{own_room_at, own_room_door};

use crate::connections::Client;

/// The tier of the own room whose door is at `at` on the client's level of
/// the inn, if there is one there.
pub(crate) fn own_door(client: &Client, at: (i64, i64)) -> Option<u8> {
    let visit = client.visit.as_ref().filter(|visit| visit.id().is_inn())?;
    own_room_door(visit.index(), at)
}

/// Whether the door at `at` is an own room's that the client has: it opens
/// for them, key or none.
pub(crate) fn owns_door(client: &Client, at: (i64, i64)) -> bool {
    own_door(client, at).is_some_and(|tier| client.inn.tiers.has(tier))
}

/// Whether the client may not step into `cell`: in an own room of the inn
/// of a tier they haven't bought.
pub(crate) fn barred(client: &Client, cell: (i64, i64)) -> bool {
    let Some(visit) = client.visit.as_ref().filter(|visit| visit.id().is_inn()) else {
        return false;
    };
    own_room_at(visit.index(), cell).is_some_and(|tier| !client.inn.tiers.has(tier))
}

#[cfg(test)]
mod tests;
