//! Moving into the own room a character has (one room at a time, owner
//! 2026-12-17): everything kept in their own rooms' copy that is not in that
//! room is gathered into it. Bags on a floor keep their separate cells, at
//! the same place from the door's corner (`bags.rs`); what lay in chests,
//! wardrobes and racks, and furniture they put down, goes into the room's
//! chests and wardrobe (`stow.rs`); whatever is left makes one bag of its
//! own. Nothing is lost. Worked from the saved copy's maps by cell, not from
//! the furniture, so it also tidies old saves (several rooms bought, things
//! left where a layout has moved). Run after buying a room and on coming
//! into the inn (`open_own_room`).

mod bags;
mod stow;

use shared::furniture::Piece;
use shared::inn::{self, OwnRoom, RoomTiers, UPSTAIRS};
use shared::item::Item;
use shared::spot::Spot;

use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::update_sight;
use crate::storage::{LevelSave, SiteId};

/// What gathering changed in a copy.
#[derive(Debug, Default)]
pub(crate) struct Gathered {
    /// Pieces put down elsewhere, taken off the level (now items).
    pub(crate) lifted: Vec<Piece>,
    /// Whether anything moved at all.
    pub(crate) moved: bool,
}

/// Gathers everything in `save` (an own rooms' copy, upstairs) into the
/// own room `tiers` has.
pub(crate) fn gather_own_room(save: &mut LevelSave, tiers: RoomTiers) -> Gathered {
    let tier = tiers.current();
    let Some(room) = inn::own_rooms().into_iter().find(|room| room.tier == tier) else {
        return Gathered::default();
    };
    let staying = standing_in(&room, save);
    let mut gathered = Gathered::default();
    let mut items: Vec<Item> = Vec::new();
    // Furniture put down outside the room comes back as items.
    let (kept, lifted): (Vec<_>, Vec<_>) = (std::mem::take(&mut save.placed).into_iter())
        .partition(|placed| inside(&room, &placed.piece));
    save.placed = kept;
    for placed in lifted {
        gathered.lifted.push(placed.piece);
        items.push(placed.item);
    }
    items.extend(stow::empty_others(save, &staying));
    let moving = bags::outside(save, &room);
    gathered.moved = !items.is_empty() || !moving.is_empty() || !gathered.lifted.is_empty();
    if !gathered.moved {
        return gathered;
    }
    let left = stow::into_room(save, &staying, items);
    let mut floor = bags::Floor::new(&room, &staying);
    for (from, bag) in moving {
        floor.put(save, bags::spot_for(&room, from), bag);
    }
    if !left.is_empty() {
        floor.put(save, bags::door_corner(&room), left);
    }
    gathered
}

/// Puts `items` away in the own room `tiers` has (`save`, its copy): in its
/// wardrobes and chests, and what they have no room for in a bag by the door.
/// The copy is gathered into that room first, so nothing kept is in the way.
pub(super) fn put_away(save: &mut LevelSave, tiers: RoomTiers, items: Vec<Item>) {
    gather_own_room(save, tiers);
    let tier = tiers.current();
    let Some(room) = inn::own_rooms().into_iter().find(|room| room.tier == tier) else {
        // Every tier has a room; if not, where a new character starts.
        let start = Spot::middle_of(inn::welcome().start);
        save.ground.entry(start).or_default().extend(items);
        return;
    };
    let staying = standing_in(&room, save);
    let left = stow::into_room(save, &staying, items);
    if !left.is_empty() {
        bags::Floor::new(&room, &staying).put(save, bags::door_corner(&room), left);
    }
}

/// The furniture in `room`: its own, and what was put down in it.
fn standing_in(room: &OwnRoom, save: &LevelSave) -> Vec<Piece> {
    (room.furniture().into_iter())
        .chain(save.placed.iter().map(|placed| placed.piece))
        .filter(|piece| inside(room, piece))
        .collect()
}

/// Whether all of `piece` stands in `room`.
fn inside(room: &OwnRoom, piece: &Piece) -> bool {
    piece.cells().all(|(x, y)| room.rect.contains(x, y))
}

/// The client has just moved from the room of `given_up` into the one they
/// have (bought while in the inn): their copy kept by `world` gathered into
/// it, its door opened and the old one shut on their own level, sent again
/// if they are upstairs. Whether they are still there.
pub(crate) fn moved_in(client: &mut Client, world: &mut ServerWorld, given_up: RoomTiers) -> bool {
    let Some(character) = client.character_id else {
        return true;
    };
    let id = SiteId::InnRoom(character);
    let mut gathered = Gathered::default();
    if world.own_room(id).is_some() {
        let save = world.site_mut(id).levels.entry(UPSTAIRS).or_default();
        gathered = gather_own_room(save, client.inn.tiers);
    }
    if gathered.moved {
        bevy::log::info!("Gathered {}'s things into their room", client.in_log());
        super::own_room::keep_own_room(client, world);
    }
    let tiers = client.inn.tiers;
    let Some(visit) = client.visit.as_mut() else {
        return true;
    };
    if !visit.id().is_inn() || visit.index() != UPSTAIRS {
        return true;
    }
    for piece in gathered.lifted {
        super::own_furniture::lift_from_level(visit, piece);
    }
    let old = inn::own_rooms()
        .into_iter()
        .find(|room| room.tier == given_up.current());
    if let Some(old) = old.filter(|_| given_up != tiers) {
        super::tiers::shut_own_door(visit, old.door);
    }
    super::tiers::open_own_door(visit, tiers);
    visit.benches_sent = Default::default();
    client.ground_told.again = true;
    update_sight(client)
}

#[cfg(test)]
mod tests;
