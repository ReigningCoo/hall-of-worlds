//! Dragons' lairs under the ground (dragons plan PR 4): a deep natural cave's
//! deepest level may be a dragon's, and then only its: one alone, asleep on
//! its hoard (`hoard`), where a creature its size has room to turn and a wide
//! way about, far from the stairs. Worked out from the site's seed, so nothing
//! is saved. The ones on high ground are `natives.ron`'s.

use std::collections::VecDeque;

use super::{FROM_STAIRS, Lair, Spawn, spawn_at};
use crate::clearance::RoomMap;
use crate::creature::CreatureKind;
use crate::dungeon::Level;
use crate::poi::PoiKind;
use crate::rng::Seed;

/// A dragon in its lair is numbered this (a level's own mobs are below 1000,
/// kept animals from 1000, a hive from 2000).
pub const LAIR_NUMBER: u32 = 3000;
/// The fewest levels a cave has for a dragon to live at its bottom: never on
/// the first level or the one under it.
const LEAST_LEVELS: u32 = 3;
/// How many such caves in 100 would have one, where dragons live on the planet:
/// about one in five has the room, so a tenth of them do.
const LAIR_PERCENT: u64 = 50;
/// How far from any stairs it lies, in cells: twice as far as other mobs.
const FROM_WAY_IN: i64 = 2 * FROM_STAIRS;
/// How many cells it must be able to walk to without squeezing, its lair among
/// them.
const ROAM: usize = 80;

/// Whether dragons lie in this kind of site: natural caves.
fn suits(site: PoiKind) -> bool {
    use PoiKind::{EarthCave, GrassyCave, IceCave, RockCave};
    matches!(site, GrassyCave | EarthCave | RockCave | IceCave)
}

/// The dragon on a level of a site (`lair`), if it is one's lair.
pub fn dragon_spawn(seed: Seed, lair: Lair, level: &Level, stairs: &[(i64, i64)]) -> Option<Spawn> {
    let kind = CreatureKind::Dragon;
    let (index, levels) = (lair.floor.index, lair.floor.levels);
    let seed = seed.derive("dragon's lair");
    let deepest = levels >= LEAST_LEVELS && index + 1 == levels;
    if !deepest || !suits(lair.site) || !lair.roster.has(kind) {
        return None;
    }
    if seed.at(&[0]) % 100 >= LAIR_PERCENT {
        return None;
    }
    let at = lair_cell(seed, kind, level, stairs)?;
    Some(spawn_at(seed, kind, LAIR_NUMBER, at))
}

/// Where one of `kind` lies: a cell with room round it for its whole body,
/// with enough more it can reach without squeezing, chosen among them all.
fn lair_cell(
    seed: Seed,
    kind: CreatureKind,
    level: &Level,
    stairs: &[(i64, i64)],
) -> Option<(i64, i64)> {
    let rooms = RoomMap::new(level, kind.def().size);
    let far = |(x, y): (i64, i64)| {
        (stairs.iter()).all(|s| (s.0 - x).abs().max((s.1 - y).abs()) >= FROM_WAY_IN)
    };
    let (min_x, min_y, width, height) = level.bounds();
    let mut cells: Vec<(i64, i64)> = (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .filter(|&cell| far(cell) && has_space(level, &rooms, cell))
        .collect();
    cells.sort_by_cached_key(|&(x, y)| (seed.at(&[1, x, y]), x, y));
    cells.into_iter().find(|&cell| roams(&rooms, cell))
}

/// Whether a creature as big as `rooms` is for can lie at `cell` and turn
/// about: dry ground with nothing on it, and none of the cells round it tight.
pub(super) fn has_space(level: &Level, rooms: &RoomMap, (x, y): (i64, i64)) -> bool {
    (-1..=1).all(|dy| {
        (-1..=1).all(|dx| {
            let (x, y) = (x + dx, y + dy);
            rooms.squeeze_at(x, y) == Some(1000)
                && level.is_walkable(x, y)
                && !level.cell(x, y).is_liquid()
                && level.furniture_at(x, y).is_none()
        })
    })
}

/// Whether it can get about from `cell`: `ROAM` cells without squeezing.
fn roams(rooms: &RoomMap, cell: (i64, i64)) -> bool {
    let mut seen = std::collections::BTreeSet::from([cell]);
    let mut queue = VecDeque::from([cell]);
    while let Some((x, y)) = queue.pop_front() {
        if seen.len() >= ROAM {
            return true;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = (x + dx, y + dy);
            if rooms.squeeze_at(next.0, next.1) == Some(1000) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    false
}

#[cfg(test)]
mod tests;
