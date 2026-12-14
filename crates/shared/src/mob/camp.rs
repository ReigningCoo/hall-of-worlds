//! Who lives in a bandit camp (Bestiary plan PR 4): the camp's own bandits,
//! one placed band (`camp_band`, the same band its ambushers on the roads
//! round it are of: `raid.rs`), and a hedge mage or two of their own band
//! who throw in with them. About the fire and in the tents, not by the way in.

use super::{Spawn, spawn_in_band};
use crate::behaviour::{Band, Member};
use crate::creature::CreatureKind;
use crate::dungeon::{Cell, Level};
use crate::poi::PoiKind;
use crate::rng::Seed;
use crate::site::Site;

/// How many bandits a camp has, inclusive (Claude's first guess).
pub const CAMP_BANDITS: (u64, u64) = (5, 9);

/// How many hedge mages, inclusive.
pub const CAMP_MAGES: (u64, u64) = (1, 2);

/// Nobody starts this near the way in, each way.
const FROM_ENTRANCE: i64 = 5;

/// Places tried for each.
const TRIES: i64 = 32;

/// The band of a camp's bandits, from its poi's map seed: its ambushers'
/// too, so they are one group.
pub fn camp_band(seed: Seed) -> Band {
    Band::placed(seed, "bandits")
}

/// The numbers of a camp's own bandits among its level's spawns (its hedge
/// mages left out), from its poi's map seed: its bounty is done when all are
/// dead (Bestiary plan PR 5), and asks this many slain.
pub fn camp_bandits(seed: Seed) -> Vec<u32> {
    let first = Site::new(PoiKind::BanditCamp, seed).level(0);
    let band = camp_band(seed);
    (camp_spawns(seed, &first.level, first.entrance).into_iter())
        .filter(|spawn| spawn.band == band)
        .map(|spawn| spawn.number)
        .collect()
}

/// A camp's people on its level (`seed`: the poi's map seed).
pub(super) fn camp_spawns(seed: Seed, level: &Level, entrance: Option<(i64, i64)>) -> Vec<Spawn> {
    let rolls = seed.derive("camp people");
    let roll = |what: i64| rolls.at(&[what]);
    let count = |(fewest, most): (u64, u64), what: i64| fewest + roll(what) % (most - fewest + 1);
    let bandits = Member {
        kind: CreatureKind::Human,
        band: camp_band(seed),
    };
    let mages = Member {
        kind: CreatureKind::Human,
        band: Band::placed(seed, "hedge_mages"),
    };
    let people = std::iter::repeat_n(bandits, count(CAMP_BANDITS, 0) as usize)
        .chain(std::iter::repeat_n(mages, count(CAMP_MAGES, 1) as usize));
    let (min_x, min_y, width, height) = level.bounds();
    let mut mobs: Vec<Spawn> = Vec::new();
    for (number, member) in people.enumerate() {
        let number = number as u32;
        let spot = (0..TRIES).find_map(|attempt| {
            let at = |what: i64| roll(100 + i64::from(number) * TRIES * 2 + what) as i64;
            let x = min_x + at(attempt * 2).rem_euclid(width);
            let y = min_y + at(attempt * 2 + 1).rem_euclid(height);
            let free = mobs.iter().all(|mob| mob.position != (x, y));
            (free && home(level, (x, y), entrance)).then_some((x, y))
        });
        if let Some(position) = spot {
            mobs.push(spawn_in_band(rolls, member, number, position));
        }
    }
    mobs
}

/// Whether someone may start at `at`: open ground or a tent's floor, with no
/// crates or sacks, away from the way in.
fn home(level: &Level, at: (i64, i64), entrance: Option<(i64, i64)>) -> bool {
    let near_entrance = entrance
        .is_some_and(|(x, y)| (at.0 - x).abs() < FROM_ENTRANCE && (at.1 - y).abs() < FROM_ENTRANCE);
    level.is_walkable(at.0, at.1)
        && matches!(level.cell(at.0, at.1), Cell::Ground | Cell::Floor)
        && level.furniture_at(at.0, at.1).is_none()
        && !near_entrance
}
