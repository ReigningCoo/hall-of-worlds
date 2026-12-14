//! Who a site level's keys go to, a door lock's or a trap safety's (traps
//! plan PR 11): the mobs it is made with, as `ServerWorld::populate` makes
//! them, so a key never goes to a mob that isn't there. A natural cave's
//! deepest level may be a hive's, and then only its members live there.

use shared::dungeon::Level;
use shared::mob::{Spawn, hive_spawns, spawns};
use shared::poi::Poi;

use crate::ServerWorld;

/// The mobs of level `index` (of `levels`) of `poi`'s site, for keys.
pub(in crate::sites) fn key_holders(
    world: &ServerWorld,
    poi: &Poi,
    (index, levels): (u32, u32),
    level: &Level,
    stairs: &[(i64, i64)],
) -> Vec<Spawn> {
    let behaviours = &world.populations.1;
    let hive = hive_spawns(
        poi.seed,
        (index, levels),
        poi.kind,
        level,
        stairs,
        behaviours,
    );
    match hive.is_empty() {
        true => spawns(poi.seed, index, poi.kind, level, stairs),
        false => hive,
    }
}

#[cfg(test)]
mod tests;
