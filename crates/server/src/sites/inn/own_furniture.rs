//! Players' own furniture (woodwork plan PR 6, owner 2026-12-01): a piece
//! carried as an item (or lying in reach) put down in the room of their own
//! they stand in, checked by `inn::may_place`, and taken back only by
//! whoever put it there. Kept in their own rooms' copy with the item it came
//! from (`LevelSave::placed`), so it is theirs alone and goes with the
//! character; generated furniture is never taken. Only their own level
//! changes: nobody else sees into their room.

use bevy::prelude::*;
use shared::door::Side;
use shared::furniture::{Holder, PlacedPiece};
use shared::id::Id;
use shared::inn::{UPSTAIRS, may_place, own_room_at};
use shared::item::Item;
use shared::protocol::{Busy, FurnitureAsk};

use super::super::doors::changed_at;
use super::super::{Visit, settle_held, update_sight};
use crate::ServerWorld;
use crate::connections::Client;
use crate::ground::{lying_stack, take_lying};
use crate::ids::new_id;
use crate::storage::SiteId;

/// Does what was asked. Whether the client is still there.
pub(crate) fn own_furniture(
    client: &mut Client,
    world: &mut ServerWorld,
    ask: FurnitureAsk,
) -> bool {
    let done = match ask {
        FurnitureAsk::Place { item, at, facing } => place(client, world, item, at, facing),
        FurnitureAsk::Lift { at } => lift(client, world, at),
    };
    if let Err(why) = done {
        debug!("Own furniture refused: {why}");
        return client.send_inventory();
    }
    client.unsaved = true;
    client.update_speed(world.action_clock.ticks());
    client.tell_busy(Busy::SetDown, 0) && client.send_inventory() && update_sight(client)
}

/// The player's own rooms' copy, and the tier of the room they stand in.
fn own_room_here(client: &Client) -> Result<(SiteId, u8), &'static str> {
    let visit = client.visit.as_ref().ok_or("not on a level")?;
    let room = visit.own_rooms().ok_or("not in the inn")?;
    let tier = own_room_at(visit.index(), visit.position()).ok_or("not in an own room")?;
    Ok((room, tier))
}

fn place(
    client: &mut Client,
    world: &mut ServerWorld,
    id: Id,
    at: (i64, i64),
    facing: Side,
) -> Result<(), &'static str> {
    let (room, tier) = own_room_here(client)?;
    let carried = client.inventory.carried_piece(id).is_some();
    let item = match carried {
        true => client.inventory.find(id).cloned(),
        false => lying_stack(client, world, id).ok(),
    };
    let form = *item
        .as_ref()
        .and_then(Item::furniture)
        .ok_or("no such furniture")?;
    let piece = form.piece(at, facing);
    let visit = client.visit.as_ref().ok_or("not on a level")?;
    may_place(&visit.level.level, visit.index(), tier, &piece).map_err(|why| why.words())?;
    let item = match carried {
        true => client.inventory.take_one(id, &mut new_id),
        false => take_lying(client, world, id).ok(),
    };
    let item = item.ok_or("couldn't take it")?;
    client.ground_told.again |= !carried;
    let by = client.character_id.ok_or("no character")?.0;
    let saved = world.site_mut(room).levels.entry(UPSTAIRS).or_default();
    saved.placed.push(PlacedPiece { piece, item, by });
    let visit = client.visit.as_mut().ok_or("not on a level")?;
    put_piece(visit, piece);
    Ok(())
}

fn lift(client: &mut Client, world: &mut ServerWorld, at: (i64, i64)) -> Result<(), &'static str> {
    let (room, _) = own_room_here(client)?;
    let by = client.character_id.ok_or("no character")?.0;
    let visit = client.visit.as_ref().ok_or("not on a level")?;
    let level = &visit.level.level;
    let piece = *(level.furniture_on_top_at(at.0, at.1))
        .or(level.furniture_at(at.0, at.1))
        .ok_or("nothing there")?;
    let saved = world.site(room).levels.get(&UPSTAIRS);
    let mine = |placed: &PlacedPiece| placed.piece == piece && placed.by == by;
    let index = (saved.map(|saved| &saved.placed).into_iter().flatten())
        .position(mine)
        .ok_or("not put there by this character")?;
    if crate::companions::keeps_someone(client, world, &piece) {
        return Err("a companion is kept in it");
    }
    let on_it = !piece.furniture.stands_on_furniture()
        && piece
            .cells()
            .any(|(x, y)| level.furniture_on_top_at(x, y).is_some());
    if on_it {
        return Err("something stands on it");
    }
    if Holder::of(piece.furniture).is_some() {
        let here = visit.held_at(at.0, at.1).ok_or("no places")?;
        let celsius = world.habitat_at(client.world_position()).celsius;
        let held = settle_held(world, here.key, here.holder, celsius);
        if held.items().next().is_some() {
            return Err("something is on it or in it");
        }
    }
    let saved = world.site_mut(room).levels.entry(UPSTAIRS).or_default();
    let placed = saved.placed.remove(index);
    let visit = client.visit.as_mut().ok_or("not on a level")?;
    take_piece(visit, &placed);
    // Into what is carried, or onto the ground if there is no room.
    if let Err(item) = (client.inventory).give(placed.item, world.stacks, &mut new_id) {
        crate::ground::put_down(client, world, item);
        client.ground_told.again = true;
    }
    Ok(())
}

/// Puts `piece` on the player's own level, sending its cells again.
fn put_piece(visit: &mut Visit, piece: shared::furniture::Piece) {
    visit.level.level.place_furniture(piece);
    for (x, y) in piece.cells() {
        changed_at(visit, x, y);
    }
}

/// Takes `placed`'s piece off the player's own level.
fn take_piece(visit: &mut Visit, placed: &PlacedPiece) {
    lift_from_level(visit, placed.piece);
}

/// Takes `piece` off the player's own level, sending its cells again.
pub(super) fn lift_from_level(visit: &mut Visit, piece: shared::furniture::Piece) {
    match piece.furniture.stands_on_furniture() {
        true => visit.level.level.remove_on_top(piece.at),
        false => visit.level.level.remove_furniture(piece.at),
    }
    for (x, y) in piece.cells() {
        changed_at(visit, x, y);
    }
}

/// Puts the pieces kept in the player's own rooms' copy on their level of
/// the inn, upstairs: floor pieces first, so candles have their table.
pub(in crate::sites) fn put_own_furniture(world: &ServerWorld, visit: &mut Visit) {
    let Some(room) = visit.own_rooms().filter(|_| visit.index() == UPSTAIRS) else {
        return;
    };
    let Some(saved) = world.own_room(room) else {
        return;
    };
    let (on_top, floor): (Vec<_>, Vec<_>) =
        (saved.placed.iter()).partition(|placed| placed.piece.furniture.stands_on_furniture());
    for placed in floor.into_iter().chain(on_top) {
        visit.level.level.place_furniture(placed.piece);
    }
}

#[cfg(test)]
mod tests;
