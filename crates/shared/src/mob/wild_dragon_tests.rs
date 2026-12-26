//! Drakes in the wilderness (dragons plan PR 1): alone or a mother with her young, very rare, and only far from
//! roads, towns and World Gates; dragons (PR 4) rarer still, always alone, and only high up; wyverns
//! (PR 5) only high up too; wyrms (PR 6) only by water, always alone.

use super::*;
use crate::creature::CreatureKind::{self, Dragon, Drake, Wyrm, Wyvern};
use crate::dungeon::{Cell, Level};

fn open_block(road: bool) -> Level {
    let mut level = Level::new(0, 0, 64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let paved = road && (31..34).contains(&y);
            level.set(x, y, if paved { Cell::DirtTrack } else { Cell::Grass });
        }
    }
    level
}

/// How many drakes there are in each of many blocks high on `biome`.
fn drakes(biome: Biome, road: bool, near: Near) -> Vec<usize> {
    of_kind(Drake, (1200, 12_000), (biome, road, near))
}

/// How many of `kind` there are in each of many blocks this high.
fn of_kind(
    kind: CreatureKind,
    (metres, blocks): (i32, i64),
    (biome, road, near): (Biome, bool, Near),
) -> Vec<usize> {
    let level = open_block(road);
    let high = Habitat {
        metres,
        ..Habitat::typical(biome)
    };
    (0..blocks)
        .map(|n| {
            let block = BlockPos { x: n, y: 7 };
            wild_spawns(Seed::new(61), block, &level, high, Roster::EVERY, near)
        })
        .map(|mobs| mobs.iter().filter(|mob| mob.kind == kind).count())
        .collect()
}

#[test]
fn drakes_are_alone_and_very_rare_far_from_everyone() {
    let found = drakes(Biome::BorealForest, false, Near::default());
    let blocks = found.iter().filter(|&&count| count > 0).count();
    assert!((1..=240).contains(&blocks), "{blocks} of {}", found.len());
    // A mother may have a few young; most are alone.
    assert!(found.iter().all(|&count| count <= 3));
    let alone = found.iter().filter(|&&count| count == 1).count();
    assert!(alone * 2 >= blocks, "{alone} of {blocks}");
}

#[test]
fn drakes_keep_away_from_roads_and_settled_land() {
    let settled = Near {
        settled: true,
        ..Near::default()
    };
    for (road, near) in [(true, Near::default()), (false, settled)] {
        let found = drakes(Biome::BorealForest, road, near);
        assert_eq!(found.iter().sum::<usize>(), 0, "{road} {near:?}");
    }
}

#[test]
fn wyverns_are_very_rare_and_only_high_up_far_from_everyone() {
    let wild = |metres, road, near| {
        let found = of_kind(Wyvern, (metres, 10_000), (Biome::BorealForest, road, near));
        // One, or a mother and her young.
        assert!(found.iter().all(|&count| count <= 3), "{road} {near:?}");
        found.iter().sum::<usize>()
    };
    let settled = Near {
        settled: true,
        ..Near::default()
    };
    let found = wild(1500, false, Near::default());
    assert!((1..=200).contains(&found), "{found}");
    assert_eq!(wild(500, false, Near::default()), 0);
    assert_eq!(wild(1500, true, Near::default()), 0);
    assert_eq!(wild(1500, false, settled), 0);
}

#[test]
fn dragons_are_rarer_than_drakes_alone_and_only_high_up() {
    let wild = (Biome::BorealForest, false, Near::default());
    let found = of_kind(Dragon, (1500, 30_000), wild);
    let dragons: usize = found.iter().sum();
    let drakes = of_kind(Drake, (1500, 30_000), wild)
        .iter()
        .filter(|&&n| n > 0)
        .count();
    assert!((1..drakes).contains(&dragons), "{dragons}, {drakes} drakes");
    assert!(found.iter().all(|&count| count <= 1));
    assert_eq!(
        of_kind(Dragon, (500, 30_000), wild).iter().sum::<usize>(),
        0
    );
    let by_road = (Biome::BorealForest, true, Near::default());
    assert_eq!(
        of_kind(Dragon, (1500, 30_000), by_road)
            .iter()
            .sum::<usize>(),
        0
    );
}

#[test]
fn wyrms_are_alone_and_only_by_water_far_from_everyone() {
    let wild = |wet: bool, near: Near| {
        let mut level = open_block(false);
        for x in (0..64).filter(|_| wet) {
            level.set(x, 32, Cell::Water);
        }
        let land = Habitat::typical(Biome::TemperateRainforest);
        (0..12_000)
            .map(|n| {
                let block = BlockPos { x: n, y: 7 };
                wild_spawns(Seed::new(61), block, &level, land, Roster::EVERY, near)
            })
            .map(|mobs| mobs.iter().filter(|mob| mob.kind == Wyrm).count())
            .collect::<Vec<_>>()
    };
    let settled = Near {
        settled: true,
        ..Near::default()
    };
    let found = wild(true, Near::default());
    let count: usize = found.iter().sum();
    assert!((1..=200).contains(&count), "{count}");
    assert!(found.iter().all(|&count| count <= 1));
    assert_eq!(wild(false, Near::default()).iter().sum::<usize>(), 0);
    assert_eq!(wild(true, settled).iter().sum::<usize>(), 0);
}
