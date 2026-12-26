//! Laying dragons' hoards (`shared::mob::hoard`): on the ground under where
//! one sleeps, once, when it is first about. The level's save remembers whose
//! have been laid, so one stolen stays stolen; in the wilderness a dragon
//! killed and come back (`wild::resets`) has a new one.

use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::Item;
use shared::item_form::{ItemOrder, make_item};
use shared::livestock::{age_hours, stages_of};
use shared::mob::{Heap, Spawn, heap_spots, hoard, hoards};
use shared::rng::Seed;
use shared::spot::Spot;

use crate::ServerWorld;
use crate::ids::new_id;
use crate::storage::SiteId;

/// Lays the hoard of each of `spawns` that sleeps on one and hasn't had it
/// laid, on level `index` of `site`. `seed` is the site's or the wild mobs'.
pub(super) fn lay_hoards(
    world: &mut ServerWorld,
    (site, index): (SiteId, u32),
    seed: Seed,
    spawns: &[Spawn],
) {
    for spawn in spawns.iter().filter(|spawn| spawn.has_hoard()) {
        let level = world.site_mut(site).levels.entry(index).or_default();
        if level.hoards.insert(spawn.number) {
            lay(world, (site, index), seed, spawn);
        }
    }
}

/// A new id for a mob of `kind`: one that keeps a hoard is newly grown (ages
/// come from ids, `livestock::age_hours`), never a hatchling on a heap of gold.
pub(super) fn id_for(kind: CreatureKind, world_minutes: u64) -> Id {
    let Some(stages) = stages_of(kind).filter(|_| hoards(kind)) else {
        return new_id();
    };
    let grown = stages.juvenile_until..2 * stages.juvenile_until;
    (0..256)
        .map(|_| new_id())
        .find(|&id| grown.contains(&age_hours(id, world_minutes, stages)))
        .unwrap_or_else(new_id)
}

fn lay(world: &mut ServerWorld, (site, index): (SiteId, u32), seed: Seed, spawn: &Spawn) {
    // What is in it is nobody's to work out from the site's own seed.
    let seed = (world.pois).apart(seed.derive("hoard").derive(&spawn.number.to_string()));
    let size = spawn.size.unwrap_or(spawn.kind.def().size);
    let spots = heap_spots(Spot::middle_of(spawn.position));
    let mut left: Vec<(Spot, Vec<Item>)> = Vec::new();
    for (which, (heap, at)) in hoard(seed, size).into_iter().zip(spots).enumerate() {
        let items = items_of(world, &heap, seed.derive(&which.to_string()));
        left.push((world.on_ground(site, at), items));
    }
    let level = world.site_mut(site).levels.entry(index).or_default();
    for (at, items) in left {
        crate::ground::lay_at(&mut level.ground, at, items);
    }
}

/// A heap as items: its good things under its coins.
fn items_of(world: &ServerWorld, heap: &Heap, seed: Seed) -> Vec<Item> {
    let made_at = Some(world.made_now());
    let things = heap.things.iter().enumerate().map(|(n, &(kind, quality))| {
        let order = ItemOrder::plain(kind, quality);
        let seed = seed.derive(&n.to_string());
        make_item(
            &order,
            CreatureKind::Human,
            new_id(),
            seed,
            made_at,
            &mut new_id,
        )
    });
    let coins = heap.coins.iter().map(|&(kind, count)| Item {
        made_at,
        count,
        ..Item::new(new_id(), kind)
    });
    things.chain(coins).collect()
}

#[cfg(test)]
pub(super) mod tests;
