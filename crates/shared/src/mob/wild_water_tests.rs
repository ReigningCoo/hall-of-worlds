//! Fish, eels and sharks in the wilderness and in sites' water (Bestiary plan
//! PR 20): only in the water, sharks only in the open sea, nobody else out on
//! the water.

use super::super::Lair;
use super::super::swimmers::{WATER_NUMBERS, water_spawns};
use super::*;
use crate::clearance::swims_in;
use crate::creature::CreatureKind::{self, *};
use crate::dungeon::{Cell, Level};
use crate::poi::PoiKind;
use crate::swim::swims;

/// A block of grass with `cell` over the columns from `from` to `to` and
/// shallows a column either side (all water when they span it).
fn block(cell: Cell, from: i64, to: i64) -> Level {
    let mut level = Level::new(0, 0, 64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let here = if (from..=to).contains(&x) {
                cell
            } else if x == from - 1 || x == to + 1 {
                Cell::Shallows
            } else {
                Cell::Grass
            };
            level.set(x, y, here);
        }
    }
    level
}

/// Every mob of `count` blocks in a row on `level`.
fn everyone(level: &Level, biome: Biome, count: i64) -> Vec<Spawn> {
    (0..count)
        .flat_map(|n| {
            wild_spawns(
                Seed::new(71),
                BlockPos { x: n, y: 17 },
                level,
                Habitat::typical(biome),
                Roster::EVERY,
                Near::default(),
            )
        })
        .collect()
}

#[test]
fn the_open_sea_has_only_swimmers_in_its_water() {
    let sea = block(Cell::Water, 0, 63);
    let mobs = everyone(&sea, Biome::Savanna, 300);
    assert!(mobs.len() > 100, "only {} in the sea", mobs.len());
    for mob in &mobs {
        assert!(swims(mob.kind), "{:?} out at sea", mob.kind);
        assert!(swims_in(&sea, mob.position.0, mob.position.1));
    }
    let count = |kind| mobs.iter().filter(|mob| mob.kind == kind).count();
    assert!(count(Shark) > 5, "{} sharks", count(Shark));
    assert!(count(Fish) > 20, "{} fish", count(Fish));
}

#[test]
fn a_river_has_fish_and_eels_in_it_but_no_sharks() {
    // A river six cells wide down the middle of the block.
    let river = block(Cell::Water, 29, 34);
    let mobs = everyone(&river, Biome::Woodland, 400);
    let swimmers: Vec<&Spawn> = mobs.iter().filter(|mob| swims(mob.kind)).collect();
    assert!(swimmers.len() > 20, "only {} swimmers", swimmers.len());
    for mob in &swimmers {
        assert!(swims_in(&river, mob.position.0, mob.position.1), "{mob:?}");
        assert_ne!(mob.kind, Shark, "a shark up a river");
    }
    assert!(swimmers.iter().any(|mob| mob.kind == Eel), "no eels");
    // Those on the land stay on the land, but for swans.
    let land = |mob: &&Spawn| !swims(mob.kind) && !crate::swim::paddles(mob.kind);
    for mob in mobs.iter().filter(land) {
        assert!(!river.cell(mob.position.0, mob.position.1).is_wet());
    }
}

#[test]
fn dry_land_has_no_swimmers() {
    let land = block(Cell::Grass, 100, 99);
    let mobs = everyone(&land, Biome::Woodland, 300);
    assert!(!mobs.is_empty());
    assert!(mobs.iter().all(|mob| !swims(mob.kind)));
}

#[test]
fn a_site_pool_may_hold_a_shoal_and_an_eel() {
    // A cave level: a floor round a pool 8 cells across.
    let mut level = Level::new(0, 0, 32, 32);
    for y in 0..32 {
        for x in 0..32 {
            let pool = (12..20).contains(&x) && (12..20).contains(&y);
            level.set(x, y, if pool { Cell::Water } else { Cell::Floor });
        }
    }
    let lair = Lair::plain(PoiKind::RockCave, 1);
    let (mut shoals, mut eels) = (0, 0);
    for seed in 0..100 {
        let mobs = water_spawns(Seed::new(seed), lair, &level, &[(1, 1)]);
        for (at, mob) in mobs.iter().enumerate() {
            assert!(matches!(mob.kind, Fish | Eel), "{:?}", mob.kind);
            assert!(swims_in(&level, mob.position.0, mob.position.1));
            assert!(mob.number >= WATER_NUMBERS);
            assert!(
                mobs[..at]
                    .iter()
                    .all(|other| other.position != mob.position)
            );
        }
        let count = |kind: CreatureKind| mobs.iter().filter(|mob| mob.kind == kind).count();
        shoals += usize::from(count(Fish) >= 2);
        eels += count(Eel);
    }
    assert!((40..=80).contains(&shoals), "{shoals} shoals in 100");
    assert!((10..=40).contains(&eels), "{eels} eels in 100");
    // A town's pond is kept, and a puddle is too small.
    let town = Lair::plain(PoiKind::Village, 0);
    assert!(water_spawns(Seed::new(3), town, &level, &[]).is_empty());
    let mut dry = level.clone();
    for y in 12..20 {
        for x in 12..20 {
            if x > 13 || y > 13 {
                dry.set(x, y, Cell::Floor);
            }
        }
    }
    assert!(water_spawns(Seed::new(3), lair, &dry, &[]).is_empty());
}
