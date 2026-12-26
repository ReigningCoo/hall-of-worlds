//! Giant arachnids in the wilderness (Bestiary plan PR 11): spiders in the
//! rainforests, scorpions in the hot desert, alone or in pairs, never out of
//! their lands.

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
            let block = BlockPos { x: n, y: 9 };
            let mobs = wild_spawns(
                Seed::new(47),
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
fn giant_spiders_live_alone_or_in_pairs_in_the_rainforest() {
    let forest = groups(Biome::TropicalRainforest);
    let spiders = of(&forest, GiantSpider);
    assert!(!spiders.is_empty());
    assert!(spiders.iter().all(|group| (1..=2).contains(&group.len())));
    let desert = groups(Biome::Desert);
    assert!(of(&desert, GiantSpider).is_empty());
}

#[test]
fn giant_scorpions_live_in_the_hot_desert() {
    let desert = groups(Biome::Desert);
    let scorpions = of(&desert, GiantScorpion);
    assert!(!scorpions.is_empty());
    assert!(scorpions.iter().all(|group| (1..=2).contains(&group.len())));
    for cold in [Biome::Tundra, Biome::BorealForest] {
        assert!(of(&groups(cold), GiantScorpion).is_empty(), "{cold:?}");
    }
}
