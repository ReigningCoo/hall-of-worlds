//! Mute swans in the wilderness: a pen and a cob on the water near the bank,
//! sometimes with cygnets they guard.

use super::super::roster::Roster;
use super::super::wild::{Habitat, wild_mob_id, wild_spawns};
use super::super::{Near, Spawn};
use crate::behaviour::{Behaviours, Member, Relation, Temper};
use crate::clearance::swims_in;
use crate::climate::Biome;
use crate::creature::CreatureKind::MuteSwan;
use crate::dungeon::{Cell, Level};
use crate::gender::Gender;
use crate::livestock::{Stage, stage_of};
use crate::rng::Seed;
use crate::wilderness::BlockPos;

/// Grass with a lake 20 cells across.
fn lake() -> Level {
    let mut level = Level::new(0, 0, 64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let wet = (20..40).contains(&x) && (20..40).contains(&y);
            level.set(x, y, if wet { Cell::Water } else { Cell::Grass });
        }
    }
    level
}

fn herds() -> Vec<Vec<Spawn>> {
    let land = Habitat::typical(Biome::SeasonalForest);
    let level = lake();
    (0..3000)
        .map(|x| {
            let block = BlockPos { x, y: 0 };
            wild_spawns(
                Seed::new(5),
                block,
                &level,
                land,
                Roster::EVERY,
                Near::default(),
            )
        })
        .filter(|mobs| mobs.first().is_some_and(|mob| mob.kind == MuteSwan))
        .collect()
}

fn member(mob: &Spawn) -> Member {
    Member {
        kind: mob.kind,
        band: mob.band,
    }
}

#[test]
fn swans_live_as_pairs_on_the_water_and_guard_their_cygnets() {
    let level = lake();
    let herds = herds();
    let mut broods = 0;
    assert!(herds.len() > 20, "{} pairs", herds.len());
    for swans in &herds {
        let swans: Vec<&Spawn> = swans.iter().filter(|mob| mob.kind == MuteSwan).collect();
        for swan in &swans {
            assert!(swims_in(&level, swan.position.0, swan.position.1));
        }
        let stage = |mob: &Spawn, hour: u64| {
            stage_of(MuteSwan, wild_mob_id(Seed::new(5), mob.number), hour * 60)
        };
        let timid = |mob: &&&Spawn| member(mob).temper() == Temper::Timid;
        let cygnets: Vec<_> = swans.iter().filter(timid).collect();
        if cygnets.is_empty() {
            assert!((swans.iter()).all(|swan| member(swan).temper() == Temper::Neutral));
            continue;
        }
        broods += 1;
        // Born together, and while they are small their parents are grown.
        let season = (0..4000).find(|&hour| {
            cygnets
                .iter()
                .all(|cygnet| stage(cygnet, hour) == Stage::Young)
        });
        let season = season.expect("small together");
        assert_eq!(stage(swans[0], season), Stage::Adult);
        assert_eq!(swans[0].gender, Gender::Female);
        assert_eq!(member(swans[0]).temper(), Temper::Territorial);
        let relation = Behaviours::built_in_ref().relation(member(swans[0]), member(cygnets[0]));
        assert_eq!(relation, Relation::Ally);
    }
    assert!(broods > 5, "{broods} broods in {}", herds.len());
    let pairs = (herds.iter()).filter(|swans| {
        swans.len() >= 2 && swans[0].gender == Gender::Female && swans[1].gender == Gender::Male
    });
    assert!(pairs.count() * 10 > herds.len() * 8);
}
