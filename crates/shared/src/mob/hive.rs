//! Hives (mob combat abilities plan PR 12): a natural cave's deepest level may
//! hold a hive of a race that lives in them (giant ants): a queen in the
//! chamber furthest from the stairs, by walking, and its members round her,
//! each of a caste by its breed's mix (`behaviour::Breed`). Worked out from the
//! site's seed and the breeds a server has (its mods' too), so nothing is saved.

use std::collections::{BTreeMap, VecDeque};

use super::looks::looks;
use super::{ATTRIBUTE_ROLL, FROM_STAIRS, PURPOSE, Spawn};
use crate::behaviour::{Band, Behaviours, Breed, Caste, Family};
use crate::creature::CreatureKind;
use crate::dungeon::Level;
use crate::gender::Gender;
use crate::poi::PoiKind;
use crate::rng::Seed;
use crate::sheet::{Attributes, Build, Trait};

/// Hive members are numbered from here on (a level's own mobs are below 1000,
/// kept animals from 1000).
pub const HIVE_NUMBERS: u32 = 2000;
/// How many natural caves in 100 with room for one (two levels or more) have a hive.
const HIVE_PERCENT: u64 = 40;
/// The races that live in hives, and how often each is a cave's.
const HIVE_RACES: &[CreatureKind] = &[CreatureKind::GiantAnt];
/// How far from the queen (by walking) members start, in cells.
const NEST_REACH: u32 = 14;
/// Marks these hashes as a hive's.
const HIVE: i64 = 0x6869_7665;

/// What a mob in a hive is to it: its hive, its caste, and its breed (by its
/// place among its race's breeds) with whether that breed stings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InHive {
    pub family: Family,
    pub caste: Caste,
    pub breed: u8,
    pub sting: bool,
}

/// Whether a kind of site is a natural cave, where hives are dug.
fn natural_cave(site: PoiKind) -> bool {
    use PoiKind::{Boulders, EarthCave, GrassyCave, RockCave};
    matches!(site, GrassyCave | EarthCave | RockCave | Boulders)
}

/// Walking distances from the stairs (or the first walkable cell) over `level`.
fn distances(level: &Level, from: &[(i64, i64)]) -> BTreeMap<(i64, i64), u32> {
    let mut far = BTreeMap::new();
    let mut queue = VecDeque::new();
    for &cell in from {
        if far.insert(cell, 0).is_none() {
            queue.push_back(cell);
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        let here = far[&(x, y)];
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = (x + dx, y + dy);
            if level.is_walkable(next.0, next.1) && !level.cell(next.0, next.1).is_liquid() {
                far.entry(next).or_insert_with(|| {
                    queue.push_back(next);
                    here + 1
                });
            }
        }
    }
    far
}

/// The queen's cell: in the cave (room) with the cell furthest from the stairs
/// by walking, the cell of that cave nearest its middle.
fn queen_cell(level: &Level, stairs: &[(i64, i64)]) -> Option<(i64, i64)> {
    let from = distances(level, stairs);
    let (&deepest, _) = (from.iter())
        .filter(|&(&(x, y), _)| level.room(x, y).is_some())
        .max_by_key(|&(&cell, &far)| (far, std::cmp::Reverse(cell)))?;
    let room = level.room(deepest.0, deepest.1);
    let cells: Vec<_> = (from.keys().copied())
        .filter(|&(x, y)| level.room(x, y) == room)
        .collect();
    let count = cells.len() as i64;
    let (sx, sy) = cells.iter().fold((0, 0), |(a, b), &(x, y)| (a + x, b + y));
    let middle = (sx / count, sy / count);
    cells
        .into_iter()
        .min_by_key(|&(x, y)| ((x - middle.0).pow(2) + (y - middle.1).pow(2), (x, y)))
}

/// A caste rolled by a breed's mix.
fn caste_rolled(breed: &Breed, roll: u64) -> Caste {
    let mix = breed.castes;
    let shares = [
        (Caste::Worker, mix.workers),
        (Caste::Scout, mix.scouts),
        (Caste::Soldier, mix.soldiers),
    ];
    let total: u64 = shares.iter().map(|&(_, n)| u64::from(n)).sum();
    let mut left = roll % total.max(1);
    for (caste, share) in shares {
        if left < u64::from(share) {
            return caste;
        }
        left -= u64::from(share);
    }
    Caste::Worker
}

/// The hive on level `index` of a site with `levels` levels, if it has one:
/// only on a natural cave's deepest level, never its first (set into the
/// wilderness). The queen first, then her members, numbered from
/// `HIVE_NUMBERS`, none within `FROM_STAIRS` of the stairs.
pub fn hive_spawns(
    seed: Seed,
    (index, levels): (u32, u32),
    site: PoiKind,
    level: &Level,
    stairs: &[(i64, i64)],
    behaviours: &Behaviours,
) -> Vec<Spawn> {
    let roll = |what: &[i64]| seed.at(&[&[PURPOSE, HIVE], what].concat());
    let deepest = levels >= 2 && index + 1 == levels;
    if !natural_cave(site) || !deepest || roll(&[0]) % 100 >= HIVE_PERCENT {
        return Vec::new();
    }
    let kind = HIVE_RACES[(roll(&[1]) % HIVE_RACES.len() as u64) as usize];
    let family = Family(roll(&[2]));
    let Some((breed_at, breed)) = Breed::rolled(&behaviours.of(kind).breeds, family) else {
        return Vec::new();
    };
    let Some(queen) = queen_cell(level, stairs) else {
        return Vec::new();
    };
    let near_stairs = |(x, y): (i64, i64)| {
        (stairs.iter()).any(|s| (s.0 - x).abs().max((s.1 - y).abs()) < FROM_STAIRS)
    };
    // Cells round the queen by walking, nearest first, hashed among equals.
    let mut round: Vec<_> = (distances(level, &[queen]).into_iter())
        .filter(|&(cell, far)| far > 0 && far <= NEST_REACH && !near_stairs(cell))
        .filter(|&((x, y), _)| level.furniture_at(x, y).is_none())
        .map(|(cell, far)| (far, roll(&[3, cell.0, cell.1]) % 4, cell))
        .collect();
    round.sort();
    let (least, most) = breed.members;
    let count = u64::from(least) + roll(&[4]) % (u64::from(most - least) + 1);
    let colour = Trait::CoatColour.choices_for(kind);
    let colour = colour
        .iter()
        .position(|c| c.name == breed.colour)
        .unwrap_or(0);
    let mut cells = std::iter::once(queen).chain(round.into_iter().map(|(.., cell)| cell));
    let mut mobs = Vec::new();
    for n in 0..=count {
        let Some(position) = cells.next() else { break };
        let number = HIVE_NUMBERS + n as u32;
        let caste = match n {
            0 => Caste::Queen,
            _ => caste_rolled(breed, roll(&[5, n as i64])),
        };
        let own = |what: i64| roll(&[6, n as i64, what]);
        // Every member of a hive is female, as an ant colony's are.
        let gender = Gender::Female;
        let mut appearance = looks(&own, kind, gender).fitted(kind, gender);
        appearance.0.insert(Trait::CoatColour, colour as u8);
        caste.show_on(&mut appearance);
        let build = Build::rolled(&mut Seed::new(own(ATTRIBUTE_ROLL)).rng());
        mobs.push(Spawn {
            number,
            kind,
            position,
            appearance,
            gender,
            alignment: None,
            attributes: caste.attributes(&Attributes::for_kind(kind, gender, &build)),
            gear: Vec::new(),
            coins: 0,
            penned: false,
            void: false,
            boss: None,
            band: Band::of_site(seed, kind),
            hive: Some(InHive {
                family,
                caste,
                breed: breed_at as u8,
                sting: breed.sting,
            }),
            size: None,
        });
    }
    mobs
}

#[cfg(test)]
mod tests;
