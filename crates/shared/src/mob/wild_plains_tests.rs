//! The plains' herds and packs (Bestiary plan PR 8): antelope, wild dogs and
//! hyenas on the savanna, bison on grassland, each pack or herd one band.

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

/// Each block's own pack or herd (the first and those of its band) on `biome`.
fn herds(biome: Biome) -> Vec<Vec<Spawn>> {
    let level = open_block();
    (0..300)
        .map(|n| {
            let block = BlockPos { x: n, y: 5 };
            let mobs = wild_spawns(
                Seed::new(31),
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
        .filter(|herd| !herd.is_empty())
        .collect()
}

fn of(herds: &[Vec<Spawn>], kind: CreatureKind) -> Vec<&Vec<Spawn>> {
    herds.iter().filter(|herd| herd[0].kind == kind).collect()
}

#[test]
fn the_savanna_has_antelope_herds_and_packs_of_wild_dogs_and_hyenas() {
    let herds = herds(Biome::Savanna);
    for kind in [Antelope, WildDog, Hyena, Jackal] {
        let these = of(&herds, kind);
        assert!(!these.is_empty(), "no {kind:?}");
        for herd in these {
            assert!(herd.iter().all(|mob| mob.kind == kind));
        }
    }
    // Wild dogs come in packs, three at the least.
    assert!(of(&herds, WildDog).iter().all(|pack| pack.len() >= 3));
    // Antelope in herds larger than a deer's.
    assert!(of(&herds, Antelope).iter().any(|herd| herd.len() > 3));
}

#[test]
fn bison_graze_the_grassland_in_herds() {
    let herds = herds(Biome::Grassland);
    let bison = of(&herds, Bison);
    assert!(!bison.is_empty());
    assert!(bison.iter().all(|herd| herd.len() >= 2));
    assert!(bison.iter().any(|herd| herd.len() > 3));
}
