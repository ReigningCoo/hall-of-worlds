//! Larger quest dungeons, by a hidden entrance near a town (owner): only the
//! quester sees it, on the world map in a chunk with no poi of its own,
//! marked like any quest poi. Towns' and cities' normal quests only; deeper
//! and wider than a cellar, with any creature of the wild places.

use std::collections::BTreeSet;

use super::dungeon::{DungeonWay, HIDDEN_KIND, QuestDungeon};
use super::givers::quest_seed;
use super::hook::slain_with_weights;
use super::plan::Plan;
use super::world::size;
use super::{Hook, QuestWorld, Step, Target};
use crate::poi::{CHUNK_SIZE, ChunkPos, EDGE_MARGIN, Poi, PoiKind};
use crate::rng::{Rng, Seed};
use crate::story::Goal;

/// Percent of a town's or city's normal quests that go down a hidden way,
/// after the cellars' share (`dungeon::NORMAL_PERCENT`). *To balance.*
pub(super) const HIDDEN_PERCENT: u64 = 8;
/// How many chunks from the town an entrance may be, and places tried.
const REACH: i64 = 3;
const TRIES: u32 = 24;

/// The plan for a hidden dungeon of `town`'s, if an empty chunk with dry land
/// is near enough: clear its creatures and reach its bottom, alongside.
/// `large`: the artifact line's last quest (owner: a large quest dungeon), 4
/// or 5 levels, wider and fuller (Claude's figures, *to balance*). `used`:
/// the chunks the town's other hidden ways down are in, this one's added.
pub(super) fn plan_hidden(
    world: &QuestWorld,
    town: &Poi,
    large: bool,
    used: &mut BTreeSet<ChunkPos>,
    rng: &mut Rng,
) -> Option<Plan> {
    let bigger = size(town.kind).unwrap_or(0) as u64;
    let (x, y) = own_entrance(world, town, used, rng)?;
    let pois = world.pois;
    used.insert(pois.chunk_at(x, y));
    let levels = match large {
        true => rng.range_u64(4, 6),
        false => rng.range_u64(2, bigger.max(1) + 2),
    } as u32;
    let size = match large {
        true => (56 + 4 * bigger as i64, 68 + 6 * bigger as i64),
        false => (40 + 4 * bigger as i64, 52 + 6 * bigger as i64),
    };
    let creatures = rng.pick_weighted(&slain_with_weights(PoiKind::Ruins, pois.roster()));
    let count = match large {
        true => rng.range_u64(12 + 3 * bigger, 18 + 4 * bigger),
        false => rng.range_u64(5 + 2 * bigger, 9 + 3 * bigger),
    } as u32;
    let per_level = (count.div_ceil(levels) + 1) as u8;
    let poi = Poi {
        kind: HIDDEN_KIND,
        chunk: pois.chunk_at(x, y),
        x,
        y,
        seed: pois.apart(Seed::new(rng.next_u64())),
        desert: false,
        roster: pois.roster(),
    };
    let dungeon = QuestDungeon {
        way: DungeonWay::Hidden,
        poi,
        levels,
        size,
        creatures,
        per_level,
    };
    let step = |goal, hook, count| Step {
        goal,
        target: Target::Dungeon {
            chunk: poi.chunk,
            hook,
            way: DungeonWay::Hidden,
        },
        count,
        after: Vec::new(),
        alternatives: Vec::new(),
        herb: None,
    };
    Some(Plan {
        steps: vec![
            step(Goal::Slay, Hook::Kills(creatures), Some(count)),
            step(Goal::Explore, Hook::Explore, None),
        ],
        place: Some(poi),
        creatures: Some((creatures, count)),
        dungeon: Some(dungeon),
        ..Plan::default()
    })
}

/// An entrance in a chunk no other of the town's is in, so the map shows
/// each. Only one that would share is moved, by a sequence of its own, so
/// that nothing else about the quests changes; it stays where it was if there
/// is no other land for it.
fn own_entrance(
    world: &QuestWorld,
    town: &Poi,
    used: &BTreeSet<ChunkPos>,
    rng: &mut Rng,
) -> Option<(i64, i64)> {
    let first = entrance(world, town, rng)?;
    let chunk = world.pois.chunk_at(first.0, first.1);
    if !used.contains(&chunk) {
        return Some(first);
    }
    let seed = quest_seed(town).derive("another entrance");
    let mut another = Seed::new(seed.at(&[first.0, first.1])).rng();
    unused_entrance(world, town, used, &mut another).or(Some(first))
}

/// A world point within `REACH` chunks of the town, in a chunk with no poi,
/// on open land and clear of its chunk's edges.
fn entrance(world: &QuestWorld, town: &Poi, rng: &mut Rng) -> Option<(i64, i64)> {
    (0..TRIES).find_map(|_| {
        let dx = rng.range_u64(0, 2 * REACH as u64 + 1) as i64 - REACH;
        let dy = rng.range_u64(0, 2 * REACH as u64 + 1) as i64 - REACH;
        point_in(world, town, (dx, dy), rng)
    })
}

/// As `entrance`, in a chunk not `used`: every chunk in reach is looked in,
/// in a random order, as few may be left.
fn unused_entrance(
    world: &QuestWorld,
    town: &Poi,
    used: &BTreeSet<ChunkPos>,
    rng: &mut Rng,
) -> Option<(i64, i64)> {
    let mut left: Vec<(i64, i64)> = (-REACH..=REACH)
        .flat_map(|dy| (-REACH..=REACH).map(move |dx| (dx, dy)))
        .collect();
    while !left.is_empty() {
        let offset = left.swap_remove(rng.range_u64(0, left.len() as u64) as usize);
        let found = (0..TRIES)
            .find_map(|_| point_in(world, town, offset, rng))
            .filter(|&(x, y)| !used.contains(&world.pois.chunk_at(x, y)));
        if found.is_some() {
            return found;
        }
    }
    None
}

/// A random point clear of the edges of the chunk `offset` from the town's,
/// if that chunk has no poi and the point is open land.
fn point_in(
    world: &QuestWorld,
    town: &Poi,
    offset: (i64, i64),
    rng: &mut Rng,
) -> Option<(i64, i64)> {
    let pois = world.pois;
    let span = (CHUNK_SIZE - 2 * EDGE_MARGIN) as u64;
    let (ox, oy) = (rng.range_u64(0, span) as i64, rng.range_u64(0, span) as i64);
    let west = (town.chunk.x + offset.0) * CHUNK_SIZE;
    let north = (town.chunk.y + offset.1) * CHUNK_SIZE;
    let x = (west + EDGE_MARGIN + ox).rem_euclid(pois.width());
    let y = north + EDGE_MARGIN + oy;
    let chunk = pois.chunk_at(x, y);
    let empty = chunk != town.chunk && pois.in_chunk(chunk).is_none();
    (empty && pois.is_open_land(x, y)).then_some((x, y))
}
