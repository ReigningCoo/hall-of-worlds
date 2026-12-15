//! Who lives in a site's water (Bestiary plan PR 20): a level with water
//! enough to swim in (a castle's moat, an oasis's or a farm's pond, a cave's
//! pool) may have a shoal of fish and an eel in it, if they live on the
//! planet (`Roster`). Sharks keep to the open sea (`wild_den`), never a site.
//! Rolled from the site's seed and the level alone, as `spawns` is.

use super::{FROM_STAIRS, Lair, Spawn, spawn_at};
use crate::clearance::swims_in;
use crate::creature::CreatureKind;
use crate::dungeon::Level;
use crate::poi::PoiKind;
use crate::rng::Seed;

/// Where a level's swimmers' numbers start, past its kept animals' and hive's.
pub(super) const WATER_NUMBERS: u32 = 2500;
/// How many cells a level needs to swim in to have anyone in its water.
const SWIM_CELLS: usize = 16;
/// How many levels with water enough have a shoal, out of 100.
const SHOAL_PERCENT: u64 = 60;
/// A shoal's fewest and most fish.
const SHOAL: (u64, u64) = (3, 6);
/// How many levels with water enough have an eel, out of 100.
const EEL_PERCENT: u64 = 25;
/// How far a shoal's fish start from its middle, in cells each way.
const SPREAD: i64 = 2;
/// Marks these hashes as being for a level's swimmers.
const PURPOSE: i64 = 0x0073_7769;

/// The swimmers in level `index`'s water (`lair`), none in towns or on farms
/// (their ponds are kept), in bandit camps, or where there is too little water.
pub(super) fn water_spawns(
    seed: Seed,
    lair: Lair,
    level: &Level,
    stairs: &[(i64, i64)],
) -> Vec<Spawn> {
    let kept = matches!(lair.site, PoiKind::Farm | PoiKind::BanditCamp);
    if lair.site.is_town() || kept {
        return Vec::new();
    }
    let away = |(x, y): (i64, i64)| {
        (stairs.iter()).all(|&(sx, sy)| (x - sx).abs().max((y - sy).abs()) >= FROM_STAIRS)
    };
    let (min_x, min_y, width, height) = level.bounds();
    let water: Vec<(i64, i64)> = (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .filter(|&(x, y)| swims_in(level, x, y) && away((x, y)))
        .collect();
    if water.len() < SWIM_CELLS {
        return Vec::new();
    }
    let index = i64::from(lair.floor.index);
    let roll = |what: i64| seed.at(&[PURPOSE, index, what]);
    let mut mobs: Vec<Spawn> = Vec::new();
    let mut number = WATER_NUMBERS;
    let mut add = |mobs: &mut Vec<Spawn>, kind, at| {
        mobs.push(spawn_at(seed, kind, number, at));
        number += 1;
    };
    if lair.roster.has(CreatureKind::Fish) && roll(0) % 100 < SHOAL_PERCENT {
        let middle = water[(roll(1) % water.len() as u64) as usize];
        let (fewest, most) = SHOAL;
        let count = fewest + roll(2) % (most - fewest + 1);
        let near: Vec<(i64, i64)> = (water.iter().copied())
            .filter(|&(x, y)| (x - middle.0).abs().max((y - middle.1).abs()) <= SPREAD)
            .collect();
        for at in 0..count.min(near.len() as u64) {
            let pick = near[((roll(10 + at as i64) + at) % near.len() as u64) as usize];
            if mobs.iter().all(|mob| mob.position != pick) {
                add(&mut mobs, CreatureKind::Fish, pick);
            }
        }
    }
    if lair.roster.has(CreatureKind::Eel) && roll(3) % 100 < EEL_PERCENT {
        let at = water[(roll(4) % water.len() as u64) as usize];
        if mobs.iter().all(|mob| mob.position != at) {
            add(&mut mobs, CreatureKind::Eel, at);
        }
    }
    mobs
}
