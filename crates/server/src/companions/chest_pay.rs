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
    let (made_at, most) = (Some(world.made_now()), world.stacks.most);
    let pay =
        |stored: &mut shared::chest::Stored| stored.pay_coins(copper, most, made_at, &mut new_id);
    let paid = with_own_chest(client, world, pay).unwrap_or(false);
    client.unsaved |= paid;
    paid
}

/// Changes what lies in the client's room chest by `change` (`true` when it
/// changed it): in the copy the home world keeps while they are in the inn,
/// else in what is saved with them. `None` with no chest.
pub(super) fn with_own_chest(
    client: &mut Client,
    world: &mut ServerWorld,
    change: impl FnOnce(&mut shared::chest::Stored) -> bool,
) -> Option<bool> {
    let (Some(character), Some(at)) = (client.character_id, own_chest(client.inn.tiers)) else {
        return None;
    };
    let level = inn::level(inn::UPSTAIRS).map(|level| level.level);
    let piece = level
        .as_ref()
        .and_then(|level| level.furniture_at(at.0, at.1).copied());
    let holder = piece.and_then(|piece| Holder::of(piece.furniture))?;
    let id = SiteId::InnRoom(character);
    if world.own_room(id).is_none() {
        return client.inn.room.stores.get_mut(&at).map(change);
    }
    let key = (id, inn::UPSTAIRS, at);
    let celsius = world.habitat_at(client.world_position()).celsius;
    let mut held = settle_held(world, key, holder, celsius);
    let changed = match &mut held {
        Held::Store(stored) => change(stored),
        _ => return Some(false),
    };
    if changed {
        keep_held(world, key, held);
    }
    Some(changed)
}
