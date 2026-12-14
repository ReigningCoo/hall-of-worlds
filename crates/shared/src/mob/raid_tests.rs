use super::*;
use crate::behaviour::Member;
use crate::climate::Biome;
use crate::dungeon::Cell;
use crate::mob::{Habitat, Roster, Spawn, wild_spawns};
use crate::wilderness::BlockPos;

/// Open grass, with a dirt track across it.
fn by_road() -> Level {
    let mut level = Level::new(0, 0, 64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let track = y == 32;
            level.set(x, y, if track { Cell::DirtTrack } else { Cell::Grass });
        }
    }
    level
}

fn bandits(mobs: &[Spawn]) -> usize {
    (mobs.iter())
        .filter(|mob| {
            let member = Member {
                kind: mob.kind,
                band: mob.band,
            };
            member.placed_key() == Some("bandits")
        })
        .count()
}

/// Every wild mob of 400 grassland blocks by a road, raided or not.
fn blocks(raid: Option<Raid>) -> Vec<Vec<Spawn>> {
    let level = by_road();
    let land = Habitat::typical(Biome::Grassland);
    (0..400)
        .map(|n| {
            let at = BlockPos { x: n, y: 9 };
            wild_spawns(Seed::new(3), at, &level, land, Roster::EVERY, raid)
        })
        .collect()
}

#[test]
fn ambushes_near_a_camp_are_much_more_common_than_away() {
    let camp = Raid {
        camp: Seed::new(77),
    };
    let away = blocks(None);
    let near = blocks(Some(camp));
    let with_bandits = |all: &[Vec<Spawn>]| all.iter().filter(|mobs| bandits(mobs) > 0).count();
    let (away, near_count) = (with_bandits(&away), with_bandits(&near));
    assert!(near_count >= 100, "{near_count} of 400 near a camp");
    assert!(
        near_count >= away * 3,
        "{near_count} near against {away} away"
    );
    // Ambushers are the camp's own band, beside the road.
    let ambushers: Vec<&Spawn> = (near.iter().flatten())
        .filter(|mob| mob.band == camp.band())
        .collect();
    assert!(ambushers.len() >= 300, "{} ambushers", ambushers.len());
    assert!(ambushers.iter().all(|mob| (mob.position.1 - 32).abs() <= 3));
}
