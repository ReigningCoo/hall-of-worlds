//! Searching (`ability::Ability::Search`, hidden pois plan PR 3): how far a
//! searcher finds hidden pois on the world map, and the chance each second of
//! finding a secret door within touching distance on a level, searching or
//! not. Its pace (Sneak's, without its quiet) is `energy`'s and `movement`'s,
//! its footsteps `noise`'s.

use crate::id::Id;
use crate::movement::FULL;
use crate::poi::FIND_DISTANCE;

/// How far a hidden poi's middle may be on the world map, squared, for a
/// searcher to find it: double the area of walking past
/// (`poi::FIND_DISTANCE`), about 11.3 points (owner, 2026-12-09).
pub const SEARCH_REACH_SQUARED: i64 = 2 * FIND_DISTANCE * FIND_DISTANCE;

/// How far a secret door may be from the player's cell to be found, in cells
/// either way: touching distance.
pub const DOOR_REACH: i64 = 1;

/// The chance a second of finding a secret door in reach while searching, per
/// mille, at Perception 100 with no Observation: 5% (owner, 2026-12-09).
pub const SEARCHING_PER_MILLE: u32 = 50;

/// The same while not searching: 0.5% (owner, 2026-12-09).
pub const PASSIVE_PER_MILLE: u32 = 5;

/// The most it can be, per mille.
pub const MOST_PER_MILLE: u32 = 500;

/// Practice for Observation per second spent searching (taken at most every
/// 5 seconds, as all practice): as Sneaking's for a slow step.
pub const SEARCH_PRACTICE: u32 = 17;

/// Perception that leaves the chance as it is.
const MEDIAN_PERCEPTION: u32 = 100;

/// How far a hidden poi may be found from on the world map, squared:
/// further while searching.
pub fn find_reach_squared(searching: bool) -> i64 {
    if searching {
        SEARCH_REACH_SQUARED
    } else {
        FIND_DISTANCE * FIND_DISTANCE
    }
}

/// The chance a second of finding one secret door in reach, per mille:
/// `SEARCHING_PER_MILLE` or `PASSIVE_PER_MILLE`, times Perception over 100,
/// times up to 1½ by Observation (`observation`, up to `movement::FULL`),
/// at most `MOST_PER_MILLE`.
pub fn door_chance_per_mille(searching: bool, perception: u16, observation: u32) -> u32 {
    let base = if searching {
        SEARCHING_PER_MILLE
    } else {
        PASSIVE_PER_MILLE
    };
    let observation = u64::from(observation.min(FULL));
    let full = u64::from(FULL);
    let chance = u64::from(base) * u64::from(perception) / u64::from(MEDIAN_PERCEPTION);
    let chance = chance * (2 * full + observation) / (2 * full);
    chance.min(u64::from(MOST_PER_MILLE)) as u32
}

/// Whether `character` finds the secret door at `door` (on map `map`) in
/// second `second`, at `per_mille`: a hash, so the same second never rolls
/// twice for the same door.
pub fn finds_door(character: Id, map: u32, door: (i64, i64), second: u64, per_mille: u32) -> bool {
    let hash =
        character
            .seed()
            .derive("search")
            .at(&[i64::from(map), door.0, door.1, second as i64]);
    hash % 1000 < u64::from(per_mille)
}

#[cfg(test)]
mod tests;
