//! The own room a character has (companions plan PR 6, one at a time since
//! 2026-12-17, `InnState::tiers`): its door stands open to them alone, in
//! their own view of the level (`open_own_door`, never kept or told to
//! anyone else), and they can't close it (`doors`' `close_near`); and
//! nobody steps into an own room of a tier they haven't, even through a
//! door someone else left open (`moves.rs` asks `barred`).

use shared::door::{Side, Swing};
use shared::inn::{RoomTiers, UPSTAIRS, own_room_at, own_room_door, own_rooms};

use crate::connections::Client;
use crate::sites::Visit;
use crate::sites::doors::changed_at;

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

/// Whether the client stands in an own room of the inn, theirs or one they
/// have given up.
pub(crate) fn in_own_room(client: &Client) -> bool {
    let Some(visit) = client.visit.as_ref().filter(|visit| visit.id().is_inn()) else {
        return false;
    };
    own_room_at(visit.index(), visit.position()).is_some()
}

/// The cell of the door of the own room the client has, on their level of
/// the inn (upstairs only).
pub(crate) fn current_door(client: &Client) -> Option<(i64, i64)> {
    let visit = client.visit.as_ref().filter(|visit| visit.id().is_inn())?;
    door_of(visit.index(), client.inn.tiers)
}

/// The door of the own room `tiers` has, on floor `index`.
fn door_of(index: u32, tiers: RoomTiers) -> Option<(i64, i64)> {
    let tier = tiers.current();
    let room = own_rooms().into_iter().find(|room| room.tier == tier);
    room.map(|room| room.door).filter(|_| index == UPSTAIRS)
}

/// Opens the door of the own room `tiers` has into the room, on the visit's
/// own level only (never kept, never told to anyone else): it always stands
/// open to its owner. A broken one stays as it is.
pub(in crate::sites) fn open_own_door(visit: &mut Visit, tiers: RoomTiers) {
    if !visit.id.is_inn() {
        return;
    }
    let Some(at) = door_of(visit.index, tiers) else {
        return;
    };
    let Some(room) = own_rooms().into_iter().find(|room| room.door == at) else {
        return;
    };
    let Some(mut door) = visit.doors.get(&at).copied() else {
        return;
    };
    if matches!(door.door.swing, Swing::Broken(_)) {
        return;
    }
    let (x, y) = at;
    let near = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
    let Some(inside) = near.into_iter().find(|&(x, y)| room.rect.contains(x, y)) else {
        return;
    };
    let runs = visit.level.level.opening_runs_east_west(x, y);
    door.door.swing = Swing::Open(Side::of(runs, at, inside));
    if let Some(lock) = door.door.lock.as_mut() {
        lock.locked = false;
    }
    set_here(visit, at, door);
}

/// Shuts the door at `at` on the visit's own level again (an own room's
/// given up), locked if it has a lock: as everyone else has it until
/// someone opens it.
pub(in crate::sites) fn shut_own_door(visit: &mut Visit, at: (i64, i64)) {
    let Some(mut door) = visit.doors.get(&at).copied() else {
        return;
    };
    if !matches!(door.door.swing, Swing::Open(_)) {
        return;
    }
    door.door.swing = Swing::Closed;
    if let Some(lock) = door.door.lock.as_mut() {
        lock.locked = true;
    }
    set_here(visit, at, door);
}

/// Sets a door on the visit's own level only, to be sent again.
fn set_here(visit: &mut Visit, (x, y): (i64, i64), door: crate::sites::doors::VisitDoor) {
    visit.doors.insert((x, y), door);
    visit.level.level.set_swing(x, y, door.door.swing);
    visit.level.level.set_locked(x, y, door.door.is_locked());
    changed_at(visit, x, y);
}

#[cfg(test)]
mod tests;
