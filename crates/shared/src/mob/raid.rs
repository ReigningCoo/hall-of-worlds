//! Bandit camps raiding the roads round them (Bestiary plan PR 4, owner's
//! design): wilderness blocks within `RAID_REACH` chunks of a camp roll an
//! ambush by the camp's own band (`camp_band`) much more often than the
//! wilderness's own bandits turn up, most where a road runs through, so the
//! danger is felt before the camp is found.

use super::camp::camp_band;
use super::wild::TRIES;
use super::wild_den::open;
use super::wild_shares::{Form, Resident};
use crate::behaviour::Band;
use crate::creature::CreatureKind;
use crate::dungeon::Level;
use crate::livestock::Place;
use crate::poi::{ChunkPos, PoiKind, PoiMap};
use crate::rng::Seed;

/// How far a camp's ambushers go, in chunks each way from its own.
pub const RAID_REACH: i64 = 3;

/// Of each 100 blocks near a camp with a road through, how many have an
/// ambush (Claude's first guess).
pub const AMBUSH_BY_ROAD_PERCENT: u64 = 35;

/// The same for blocks near a camp without a road.
pub const AMBUSH_OFF_ROAD_PERCENT: u64 = 6;

/// How many bandits lie in wait, inclusive.
pub(super) const AMBUSH_PACK: (u64, u64) = (3, 5);

/// Which of a block's rolls says whether it has an ambush.
pub(super) const AMBUSH_ROLL: i64 = 95;

/// Where an ambush's members are numbered from among a block's.
pub(super) const AMBUSH_MEMBERS: i64 = 300;

/// The camp a wilderness block is raided from: its poi's map seed, which its
/// band comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Raid {
    pub camp: Seed,
}

impl Raid {
    /// The ambushers' band: the camp's own.
    pub fn band(self) -> Band {
        camp_band(self.camp)
    }

    /// How likely a block is to have an ambush, in 100, with a road or not.
    pub(super) fn percent(road: bool) -> u64 {
        if road {
            AMBUSH_BY_ROAD_PERCENT
        } else {
            AMBUSH_OFF_ROAD_PERCENT
        }
    }

    /// The ambushers as a block's resident.
    pub(super) fn resident() -> Resident {
        Resident {
            kind: CreatureKind::Human,
            form: Form::Native,
            place: Place::NearPeople,
            pack: AMBUSH_PACK,
            band: Some("bandits"),
        }
    }
}

/// The nearest bandit camp within `RAID_REACH` chunks of `chunk` (ties by
/// the smaller chunk), raiding round it: `None` if there is none. Camps
/// `cleared` (their bounty's band slain, Bestiary plan PR 5) raid no more.
pub fn raid_near(
    pois: &PoiMap,
    chunk: ChunkPos,
    cleared: impl Fn(ChunkPos) -> bool,
) -> Option<Raid> {
    let mut camps: Vec<(i64, ChunkPos, Seed)> = Vec::new();
    for dy in -RAID_REACH..=RAID_REACH {
        for dx in -RAID_REACH..=RAID_REACH {
            let at = ChunkPos {
                x: chunk.x + dx,
                y: chunk.y + dy,
            };
            let Some(poi) = pois.in_chunk(at) else {
                continue;
            };
            if poi.kind == PoiKind::BanditCamp && !cleared(poi.chunk) {
                camps.push((dx.abs().max(dy.abs()), poi.chunk, poi.seed));
            }
        }
    }
    camps.sort_by_key(|&(distance, chunk, _)| (distance, chunk.y, chunk.x));
    camps.first().map(|&(_, _, camp)| Raid { camp })
}

/// Where an ambush lies in wait: one of the block's road cells (its members
/// start on open ground beside it), else any open ground.
pub(super) fn ambush_den(level: &Level, roll: &impl Fn(i64) -> u64) -> Option<(i64, i64)> {
    let (min_x, min_y, width, height) = level.bounds();
    let roads: Vec<(i64, i64)> = (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .filter(|&(x, y)| level.cell(x, y).is_road())
        .collect();
    if !roads.is_empty() {
        return Some(roads[(roll(400) % roads.len() as u64) as usize]);
    }
    (0..TRIES).find_map(|attempt| {
        let x = min_x + (roll(402 + attempt * 2) % width as u64) as i64;
        let y = min_y + (roll(403 + attempt * 2) % height as u64) as i64;
        open(level, x, y).then_some((x, y))
    })
}

/// How far from a town or a World Gate what keeps away from people lives, in chunks
/// each way (`Place::Remote`).
pub const SETTLED_REACH: i64 = 3;

/// What is not far off from a wilderness block, for who lives there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Near {
    /// The bandit camp raiding round it, if any.
    pub raid: Option<Raid>,
    /// Whether a town or a World Gate is within `SETTLED_REACH`.
    pub settled: bool,
}

impl Near {
    /// What is near a block in `chunk`, camps `cleared` left out (`raid_near`).
    pub fn of(pois: &PoiMap, chunk: ChunkPos, cleared: impl Fn(ChunkPos) -> bool) -> Self {
        Self {
            raid: raid_near(pois, chunk, cleared),
            settled: settled_near(pois, chunk),
        }
    }
}

/// Whether a town or a World Gate is within `SETTLED_REACH` chunks of `chunk`.
fn settled_near(pois: &PoiMap, chunk: ChunkPos) -> bool {
    let columns = pois.columns();
    let gate = pois.world_gates().gates.iter().any(|gate| {
        let across = (gate.chunk.x - chunk.x).rem_euclid(columns);
        let across = across.min(columns - across);
        across.max((gate.chunk.y - chunk.y).abs()) <= SETTLED_REACH
    });
    let reach = -SETTLED_REACH..=SETTLED_REACH;
    gate || reach.clone().any(|dy| {
        reach.clone().any(|dx| {
            let at = ChunkPos {
                x: chunk.x + dx,
                y: chunk.y + dy,
            };
            pois.in_chunk(at).is_some_and(|poi| poi.kind.is_town())
        })
    })
}

#[cfg(test)]
#[path = "raid_tests.rs"]
mod tests;
