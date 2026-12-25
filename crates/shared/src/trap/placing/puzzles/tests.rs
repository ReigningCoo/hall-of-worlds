use std::collections::BTreeSet;

use super::odds::levitated_over;
use super::walk::{FloorCell, SiteWalk};
use super::*;
use crate::creature::CreatureKind;
use crate::door::reach_without;
use crate::id::stand_ins;
use crate::poi::PoiKind;
use crate::site::{Exit, Site, SiteLevel};
use crate::trap::{Denizen, TrapGround, place_traps};

const BUILT: [PoiKind; 8] = [
    PoiKind::Castle,
    PoiKind::Fort,
    PoiKind::StoneTower,
    PoiKind::WoodenTower,
    PoiKind::Crypt,
    PoiKind::BloodyCrypt,
    PoiKind::Mausoleum,
    PoiKind::StonePyramid,
];

fn levels(kind: PoiKind, seed: u64) -> Vec<SiteLevel> {
    let site = Site::new(kind, Seed::new(seed));
    (0..site.levels()).map(|index| site.level(index)).collect()
}

fn entrance(index: u32, level: &SiteLevel) -> Option<(i64, i64)> {
    (index == 0).then(|| level.arrive(Exit::WorldMap))
}

/// Each floor's traps as `place_traps` gives them, with `kobolds` kobolds
/// on each floor (more traps, and kobolds' share of puzzles).
fn traps(kind: PoiKind, seed: u64, levels: &[SiteLevel], kobolds: u32) -> Vec<Vec<SetTrap>> {
    let mut ids = stand_ins();
    (levels.iter().enumerate())
        .map(|(index, site_level)| {
            let index = index as u32;
            let mut starts: Vec<(i64, i64)> =
                site_level.stairs.iter().map(|s| (s.x, s.y)).collect();
            starts.extend(entrance(index, site_level));
            let reach = reach_without(&site_level.level, &starts, &BTreeSet::new());
            let denizens: Vec<Denizen> = (0..kobolds)
                .map(|number| Denizen {
                    number,
                    kind: CreatureKind::Kobold,
                    at: starts[0],
                })
                .collect();
            let ground = TrapGround {
                level: &site_level.level,
                starts: &starts,
                reach: &reach,
                from_way_in: &reach,
                has_below: true,
            };
            place_traps(
                Seed::new(seed),
                (TrapSite::Poi(kind), index),
                &ground,
                &denizens,
                &mut ids,
            )
            .traps
        })
        .collect()
}

fn floors<'a>(
    levels: &'a [SiteLevel],
    none: &'a BTreeSet<(i64, i64)>,
    makers: bool,
) -> Vec<PuzzleFloor<'a>> {
    (levels.iter().enumerate())
        .map(|(index, site_level)| PuzzleFloor {
            index: index as u32,
            level: &site_level.level,
            stairs: &site_level.stairs,
            entrance: entrance(index as u32, site_level),
            locked: none,
            makers,
        })
        .collect()
}

/// A site's traps with its puzzles placed.
fn puzzled(kind: PoiKind, seed: u64, kobolds: u32) -> (Vec<SiteLevel>, Vec<Vec<SetTrap>>) {
    let levels = levels(kind, seed);
    let mut traps = traps(kind, seed, &levels, kobolds);
    let none = BTreeSet::new();
    let floors = floors(&levels, &none, kobolds > 0);
    place_puzzles(Seed::new(seed), TrapSite::Poi(kind), &floors, &mut traps);
    (levels, traps)
}

fn cell_of(trap: &SetTrap, slot: usize) -> FloorCell {
    let (x, y) = trap.at.cell();
    (slot, (i64::from(x), i64::from(y)))
}

fn part_cell(part: &PuzzlePart) -> FloorCell {
    let (x, y) = part.at.cell;
    (part.at.level as usize, (i64::from(x), i64::from(y)))
}

/// Every puzzle trap: its cell, whether Levitate passes it, and its puzzle.
fn puzzles(traps: &[Vec<SetTrap>]) -> Vec<(FloorCell, bool, Puzzle)> {
    (traps.iter().enumerate())
        .flat_map(|(slot, floor)| floor.iter().map(move |trap| (slot, trap)))
        .filter_map(|(slot, trap)| {
            let puzzle = trap.puzzle.clone()?;
            Some((cell_of(trap, slot), levitated_over(trap), puzzle))
        })
        .collect()
}

/// Checks a site's puzzles: each part reached without passing its own
/// trap, an order to solve them all from the way in, and at most 5% of
/// parts needing Levitate. Gives (puzzles, parts, parts on another floor).
fn check(kind: PoiKind, seed: u64, kobolds: u32) -> (usize, usize, usize) {
    let (levels, traps) = puzzled(kind, seed, kobolds);
    let none = BTreeSet::new();
    let floors = floors(&levels, &none, kobolds > 0);
    let walk = SiteWalk::new(&floors);
    let all = puzzles(&traps);
    let (mut parts, mut other_floor) = (0, 0);
    for (cell, _, puzzle) in &all {
        let reach = walk.reach(&BTreeSet::from([*cell]));
        assert!((LEAST_PARTS..=crate::trap::MOST_PARTS).contains(&puzzle.parts.len()));
        assert!(!puzzle.is_solved(), "{kind:?} {seed}: starts solved");
        assert!(puzzle.right_count() <= 1, "{kind:?} {seed}: too many right");
        for part in &puzzle.parts {
            assert!(
                reach.contains_key(&part_cell(part)),
                "{kind:?} {seed}: a part past its own trap"
            );
            parts += 1;
            other_floor += usize::from(part.at.level as usize != cell.0);
        }
    }
    let mut unsolved: Vec<usize> = (0..all.len()).collect();
    let mut levitating = 0;
    while !unsolved.is_empty() {
        let blocked: BTreeSet<FloorCell> = unsolved.iter().map(|&i| all[i].0).collect();
        let strict = walk.reach(&blocked);
        let next = unsolved.iter().position(|&i| {
            let mut past: BTreeSet<FloorCell> = (unsolved.iter())
                .filter(|&&j| !all[j].1)
                .map(|&j| all[j].0)
                .collect();
            past.insert(all[i].0);
            let lifted = walk.reach(&past);
            (all[i].2.parts.iter()).all(|p| lifted.contains_key(&part_cell(p)))
        });
        let next = next.unwrap_or_else(|| panic!("{kind:?} {seed}: no puzzle can be solved next"));
        let i = unsolved.remove(next);
        levitating += (all[i].2.parts.iter())
            .filter(|p| !strict.contains_key(&part_cell(p)))
            .count();
    }
    assert!(
        levitating as u64 * 100 <= LEVITATE_PART_PERCENT * parts as u64,
        "{kind:?} {seed}"
    );
    let depths = walk.depths(floors.len());
    for (slot, floor) in traps.iter().enumerate() {
        for trap in floor.iter().filter(|t| t.puzzle.is_some()) {
            assert_eq!(trap.safety.map(|s| s.kind), Some(SafetyKind::Puzzle));
            assert_eq!(trap.safe, Safe::Armed);
            let depth = depths[slot].expect("reached");
            assert!(depth >= PUZZLE_FROM_DEPTH, "{kind:?} {seed}: too shallow");
        }
    }
    (all.len(), parts, other_floor)
}

#[test]
fn parts_reachable_and_always_an_order() {
    let (mut puzzles, mut parts, mut other) = (0, 0, 0);
    for kind in BUILT {
        for seed in 0..12 {
            for kobolds in [0, 8] {
                let (p, n, o) = check(kind, seed, kobolds);
                (puzzles, parts, other) = (puzzles + p, parts + n, other + o);
            }
        }
    }
    assert!(puzzles >= 10, "only {puzzles} puzzles");
    assert!(
        other > 0 && other < parts,
        "{other} of {parts} parts on another floor"
    );
}

#[test]
fn no_two_parts_share_a_wall() {
    for kind in BUILT {
        for seed in 0..12 {
            let mut walls = BTreeSet::new();
            for (_, _, puzzle) in puzzles(&puzzled(kind, seed, 8).1) {
                for part in &puzzle.parts {
                    let Some(wall) = part.at.wall else { continue };
                    assert!(walls.insert((part.at.level, wall)), "{kind:?} {seed}");
                }
            }
        }
    }
}

/// Two cells either side of a wall one cell thick, with no other wall by.
#[test]
fn a_wall_with_a_part_in_it_takes_none_from_its_other_side() {
    let mut level = Level::new(0, 0, 7, 5);
    for (x, y) in (0..5).flat_map(|y| (0..7).map(move |x| (x, y))) {
        level.set(x, y, crate::dungeon::Cell::Floor);
    }
    level.set(3, 2, crate::dungeon::Cell::Wall);
    let none = BTreeSet::new();
    let floors = [PuzzleFloor {
        index: 0,
        level: &level,
        stairs: &[],
        entrance: None,
        locked: &none,
        makers: false,
    }];
    let mut walls = Walls::new();
    let (_, first) = parts::part_at(&floors, (0, (2, 2)), 0, &walls);
    assert_eq!(first.wall, Some((3, 2)));
    walls.insert((0, (3, 2)));
    let (kind, second) = parts::part_at(&floors, (0, (4, 2)), 0, &walls);
    assert_eq!(
        (kind, second.wall),
        (crate::trap::PartKind::FloorStone, None)
    );
}

#[test]
fn same_for_the_same_seed() {
    for kind in [PoiKind::Castle, PoiKind::StoneTower, PoiKind::Crypt] {
        for seed in 0..4 {
            assert_eq!(puzzled(kind, seed, 8).1, puzzled(kind, seed, 8).1);
        }
    }
}

#[test]
fn never_in_natural_caves() {
    for kind in [PoiKind::RockCave, PoiKind::EarthCave, PoiKind::IceCave] {
        for seed in 0..6 {
            assert!(
                puzzles(&puzzled(kind, seed, 8).1).is_empty(),
                "{kind:?} {seed}"
            );
        }
    }
    assert!(!has_puzzles(TrapSite::QuestDungeon));
}

#[test]
fn deeper_floors_more_often() {
    assert_eq!(puzzle_percent(0, true), 0);
    assert_eq!(puzzle_percent(1, false), 0);
    assert_eq!(puzzle_percent(2, false), PUZZLE_PERCENT);
    assert_eq!(
        puzzle_percent(3, false),
        PUZZLE_PERCENT + PUZZLE_PERCENT_PER_FLOOR
    );
    assert_eq!(puzzle_percent(20, false), PUZZLE_MOST_PERCENT);
    assert_eq!(
        puzzle_percent(20, true),
        PUZZLE_MOST_PERCENT + KOBOLD_PUZZLE_PERCENT
    );
}
