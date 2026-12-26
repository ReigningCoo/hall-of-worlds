//! Snakes in the wilderness (Bestiary plan PR 13): vipers alone in hot, dry
//! lands, pythons alone in the hot forests, neither in the cold.

use super::*;
use crate::creature::CreatureKind::{self, *};
use crate::dungeon::{Cell, Level};

fn open_block() -> Level {
    let mut level = Level::new(0, 0, 64, 64);
    for y in 0..64 {
        for x in 0..64 {
            level.set(x, y, Cell::Grass);
        }
    }
    level
}

/// Each block's first group (those of its first mob's band) on `biome`.
fn groups(biome: Biome) -> Vec<Vec<Spawn>> {
    let level = open_block();
    (0..400)
        .map(|n| {
            let block = BlockPos { x: n, y: 13 };
            let mobs = wild_spawns(
                Seed::new(59),
                block,
                &level,
                Habitat::typical(biome),
                Roster::EVERY,
                Near::default(),
            );
            let band = mobs.first().map(|mob| mob.band);
            mobs.into_iter()
                .filter(|mob| Some(mob.band) == band)
                .collect::<Vec<_>>()
        })
        .filter(|group| !group.is_empty())
        .collect()
}

fn of(groups: &[Vec<Spawn>], kind: CreatureKind) -> Vec<&Vec<Spawn>> {
    groups
        .iter()
        .filter(|group| group[0].kind == kind)
        .collect()
}

#[test]
fn vipers_live_alone_in_the_desert() {
    let desert = groups(Biome::Desert);
    let vipers = of(&desert, Viper);
    assert!(!vipers.is_empty());
    assert!(vipers.iter().all(|group| group.len() == 1));
}

#[test]
fn pythons_live_alone_in_the_rainforest() {
    let forest = groups(Biome::TropicalRainforest);
    let pythons = of(&forest, Python);
    assert!(!pythons.is_empty());
    assert!(pythons.iter().all(|group| group.len() == 1));
}

#[test]
fn snakes_keep_out_of_the_cold() {
    for biome in [Biome::Tundra, Biome::BorealForest] {
        let here = groups(biome);
        for kind in [Viper, Python] {
            assert!(of(&here, kind).is_empty(), "{kind:?} in {biome:?}");
        }
    }
}
