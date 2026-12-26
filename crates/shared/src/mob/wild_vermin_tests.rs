//! Giant vermin in the wilderness (Bestiary plan PR 12): beetles a few
//! together on the forest floor, centipedes alone in the damp forests, neither
//! in the desert or the cold.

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
            let block = BlockPos { x: n, y: 11 };
            let mobs = wild_spawns(
                Seed::new(53),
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
fn giant_beetles_and_centipedes_live_in_the_rainforest() {
    let forest = groups(Biome::TropicalRainforest);
    let beetles = of(&forest, GiantBeetle);
    assert!(!beetles.is_empty());
    assert!(beetles.iter().all(|group| (1..=3).contains(&group.len())));
    let centipedes = of(&forest, GiantCentipede);
    assert!(!centipedes.is_empty());
    assert!(centipedes.iter().all(|group| group.len() == 1));
}

#[test]
fn giant_vermin_keep_out_of_the_desert_and_the_cold() {
    for biome in [Biome::Desert, Biome::Tundra] {
        let here = groups(biome);
        for kind in [GiantBeetle, GiantCentipede] {
            assert!(of(&here, kind).is_empty(), "{kind:?} in {biome:?}");
        }
    }
}
