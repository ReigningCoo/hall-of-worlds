//! A kept hireling's retainer taken from coins lying in its owner's room
//! chest at The Way Inn (companions' home plan PR 3), so it isn't missed
//! while they are away: the open tier's chest, in the copy the home world
//! keeps while they are in the inn, else in what is saved with them.

use shared::furniture::{Held, Holder};
use shared::inn;

use crate::ServerWorld;
use crate::connections::Client;
use crate::ids::new_id;
use crate::quests::tutorial::own_chest;
use crate::sites::{keep_held, settle_held};
use crate::storage::SiteId;

/// Pays `copper` from the client's room chest: `false`, and nothing taken,
/// if it hasn't that much lying in it (or no room for the change).
pub(super) fn pay_from_chest(client: &mut Client, world: &mut ServerWorld, copper: u64) -> bool {
    let (Some(character), Some(at)) = (client.character_id, own_chest()) else {
        return false;
    };
    let level = inn::level(inn::UPSTAIRS).map(|level| level.level);
    let piece = level
        .as_ref()
        .and_then(|level| level.furniture_at(at.0, at.1).copied());
    let Some(holder) = piece.and_then(|piece| Holder::of(piece.furniture)) else {
        return false;
    };
    let (made_at, most) = (Some(world.made_now()), world.stacks.most);
    let pay =
        |stored: &mut shared::chest::Stored| stored.pay_coins(copper, most, made_at, &mut new_id);
    let id = SiteId::InnRoom(character);
    let paid = if world.own_room(id).is_some() {
        let key = (id, inn::UPSTAIRS, at);
        let celsius = world.habitat_at(client.world_position()).celsius;
        let mut held = settle_held(world, key, holder, celsius);
        let paid = match &mut held {
            Held::Store(stored) => pay(stored),
            _ => false,
        };
        keep_held(world, key, held);
        paid
    } else {
        client.inn.room.stores.get_mut(&at).is_some_and(pay)
    };
    client.unsaved |= paid;
    paid
}
