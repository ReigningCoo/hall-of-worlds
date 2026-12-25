//! Who a site level's keys go to, a door lock's or a trap safety's (traps
//! plan PR 11): the mobs it is made with, as `ServerWorld::populate` makes
//! them, so a key never goes to a mob that isn't there. A natural cave's
//! deepest level may be a hive's, and then only its members live there. Never
//! a penned animal or one that lives in the water: nobody looks for a key
//! there.

use shared::mob::{Floor, Lair, Spawn, hive_spawns, site_spawns};
use shared::poi::Poi;
use shared::site::SiteLevel;
use shared::swim::swims;

use crate::ServerWorld;

/// The mobs of level `floor` of `poi`'s site, for keys.
pub(in crate::sites) fn key_holders(
    world: &ServerWorld,
    poi: &Poi,
    floor: Floor,
    level: &SiteLevel,
    stairs: &[(i64, i64)],
) -> Vec<Spawn> {
    let behaviours = &world.populations.1;
    let hive = hive_spawns(
        poi.seed,
        (floor.index, floor.levels),
        poi.kind,
        &level.level,
        stairs,
        behaviours,
    );
    if !hive.is_empty() {
        return hive;
    }
    let land = world.habitat_of_poi(poi);
    let mut mobs = site_spawns(poi.seed, Lair::of(poi, floor), level, stairs, land);
    mobs.retain(|spawn| !spawn.penned && !swims(spawn.kind));
    mobs
}

#[cfg(test)]
mod tests;
