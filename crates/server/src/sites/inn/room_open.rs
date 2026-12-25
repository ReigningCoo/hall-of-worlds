//! Whether someone may be put where they were in the inn: a character last
//! saved upstairs under an older layout may have been where a room now is that
//! is always locked, or one they haven't, with no way out of it.

use shared::inn::{RoomKind, rooms};

use crate::connections::Client;
use crate::storage::SiteId;

/// Whether the client may arrive at `cell` of level `index` of site `id`:
/// anywhere but in a room of the inn that is locked to them.
pub(in crate::sites) fn may_be_at(
    client: &Client,
    (id, index): (SiteId, u32),
    (x, y): (i64, i64),
) -> bool {
    if !id.is_inn() {
        return true;
    }
    let room = rooms(index).into_iter().find(|room| room.contains(x, y));
    match room.map(|room| room.kind) {
        Some(RoomKind::OwnRoom { tier }) => client.inn.tiers.has(tier),
        Some(RoomKind::Treasury | RoomKind::Bedroom { .. } | RoomKind::Spare) => false,
        _ => true,
    }
}

#[cfg(test)]
mod tests;
