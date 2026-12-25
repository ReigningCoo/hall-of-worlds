//! Leaving The Way Inn (owner, 2026-12-24): the inn's own things (`item::OfInn`)
//! and what was made from them stay behind, wherever their holder keeps them,
//! and what its food and drink did ends. What was bought, given or made from
//! one's own things is kept.

use shared::furniture::Held;
use shared::item::{Item, strip_loose};
use std::collections::BTreeMap;

use crate::connections::Client;
use crate::storage::LevelSave;

/// Takes back all of the inn's from the client, their own room (`inn.room`, no
/// longer kept by the home world), receive box and companions, at `now`.
/// `false` if they have gone.
pub(super) fn take_back(client: &mut Client, now: u64) -> bool {
    client.inventory.strip_inns();
    let left = strip_room(&mut client.inn.room);
    if !left.is_empty() {
        super::gather::put_away(&mut client.inn.room, client.inn.tiers, left);
    }
    for kept in &mut client.companions.kept {
        if let Some(gear) = &mut kept.save.gear {
            gear.strip_inns();
        }
    }
    client.unsaved = true;
    client.strip_received() && client.send_inventory() && client.end_inns_effects(now)
}

/// Takes the inn's things out of an own room: what is left of any that no
/// longer goes back in its place.
fn strip_room(room: &mut LevelSave) -> Vec<Item> {
    room.ground.values_mut().for_each(|bag| {
        strip_loose(bag);
    });
    room.ground.retain(|_, bag| !bag.is_empty());
    let mut left = Vec::new();
    macro_rules! strip {
        ($($map:ident: $held:ident),*) => {$(
            let take = |held| match held {
                Held::$held(on) => Some(on),
                _ => None,
            };
            strip_held(&mut room.$map, Held::$held, take, &mut left);
        )*};
    }
    strip!(benches: Bench, racks: Casks, bottle_racks: Bottles, bars: Bar, fireplaces: Fire, stores: Store);
    left
}

/// The same for one sort of furniture, each `T` turned into a `Held` and back.
fn strip_held<T>(
    map: &mut BTreeMap<(i64, i64), T>,
    wrap: fn(T) -> Held,
    unwrap: fn(Held) -> Option<T>,
    left: &mut Vec<Item>,
) {
    for (at, on) in std::mem::take(map) {
        let mut held = wrap(on);
        left.extend(held.strip_inns());
        map.extend(unwrap(held).map(|on| (at, on)));
    }
}

#[cfg(test)]
mod tests;
