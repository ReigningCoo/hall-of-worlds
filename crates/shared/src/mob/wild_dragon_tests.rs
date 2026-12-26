//! Drakes in the wilderness (dragons plan PR 1): alone or a mother with her young, very rare, and only far from
//! roads, towns and World Gates.

use super::*;
use crate::creature::CreatureKind::Drake;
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
    let level = open_block(road);
    let high = Habitat {
        metres: 1200,
        ..Habitat::typical(biome)
    };
    (0..3000)
        .map(|n| {
            let block = BlockPos { x: n, y: 7 };
            wild_spawns(Seed::new(61), block, &level, high, Roster::EVERY, near)
        })
        .map(|mobs| mobs.iter().filter(|mob| mob.kind == Drake).count())
        .collect()
}

#[test]
fn drakes_are_alone_and_very_rare_far_from_everyone() {
    let found = drakes(Biome::BorealForest, false, Near::default());
    let blocks = found.iter().filter(|&&count| count > 0).count();
    assert!((1..=60).contains(&blocks), "{blocks} of {}", found.len());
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
