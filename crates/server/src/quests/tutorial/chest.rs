//! The chest in the player's own room at the inn (the first chest of the
//! room they have, by the bed), filled once per character with the Room
//! quest's things when it is taken (`Chapter::chest`), for existing
//! characters too. Wages and mending reach it too (`companions`).

use shared::furniture::{Furniture, Held, Holder};
use shared::inn::{self, RoomTiers};
use shared::item::Item;
use shared::tutorial::Gift;

use super::gifts::gift_items;
use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::{keep_held, settle_held};
use crate::storage::SiteId;

/// The cell of the first chest upstairs of the own room a character has
/// (`tiers`), north to south then west to east.
pub(crate) fn own_chest(tiers: RoomTiers) -> Option<(i64, i64)> {
    let tier = tiers.current();
    let room = inn::own_rooms().into_iter().find(|r| r.tier == tier)?;
    let mut chests: Vec<(i64, i64)> = (room.furniture().into_iter())
        .filter(|piece| matches!(piece.furniture, Furniture::Chest { .. }))
        .map(|piece| piece.at)
        .collect();
    chests.sort_by_key(|&(x, y)| (y, x));
    chests.first().copied()
}

/// Puts `gifts` into the client's own chest: in the copy the home world
/// keeps while they are in the inn, else in what is saved with them.
/// Anything that doesn't fit is given to them instead.
pub(super) fn fill(client: &mut Client, world: &mut ServerWorld, gifts: &[Gift]) {
    let (Some(character), Some(at)) = (client.character_id, own_chest(client.inn.tiers)) else {
        return;
    };
    let items: Vec<Item> = (gifts.iter())
        .flat_map(|gift| gift_items(gift, client.inventory.creature, world.made_now()))
        .collect();
    let level = inn::level(inn::UPSTAIRS).map(|level| level.level);
    let piece = level
        .as_ref()
        .and_then(|level| level.furniture_at(at.0, at.1).copied());
    let Some(holder) = piece.and_then(|piece| Holder::of(piece.furniture)) else {
        return;
    };
    let id = SiteId::InnRoom(character);
    let left = if world.own_room(id).is_some() {
        let key = (id, inn::UPSTAIRS, at);
        let celsius = world.habitat_at(client.world_position()).celsius;
        let mut held = settle_held(world, key, holder, celsius);
        let left = put_all(&mut held, items);
        keep_held(world, key, held);
        left
    } else {
        let room = &mut client.inn.room;
        let mut held = match room.stores.remove(&at) {
            Some(stored) => Held::Store(stored),
            None => Held::new(holder),
        };
        let left = put_all(&mut held, items);
        if let Held::Store(stored) = held {
            room.stores.insert(at, stored);
        }
        left
    };
    for item in left {
        if let Err(item) = client
            .inventory
            .give(item, world.stacks, &mut crate::ids::new_id)
        {
            crate::ground::put_down(client, world, item);
        }
    }
    client.unsaved = true;
}

/// Puts each item into `held`: those it won't take.
fn put_all(held: &mut Held, items: Vec<Item>) -> Vec<Item> {
    let Held::Store(stored) = held else {
        return items;
    };
    let mut left = Vec::new();
    for item in items {
        if stored.put(item.clone()).is_err() {
            left.push(item);
        }
    }
    left
}
