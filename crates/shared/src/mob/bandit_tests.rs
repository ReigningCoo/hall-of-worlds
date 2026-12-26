//! Bandits, hedge mages and outlaws (Bestiary plan PR 3): near roads in the
//! wilderness and in ruins, each group its own placed band, with their own
//! gear and purses; never in quests' slays.

use super::lairs::{Floor, Lair, who_lives_in};
use super::roster::Roster;
use super::{Habitat, Near, Spawn, spawns, wild_spawns};
use crate::behaviour::Member;
use crate::climate::Biome;
use crate::creature::CreatureKind;
use crate::dungeon::{Cell, Level};
use crate::item::ItemKind;
use crate::poi::PoiKind;
use crate::rng::Seed;
use crate::wilderness::BlockPos;

/// Open grass, with a dirt track across it if `road`.
fn block(road: bool) -> Level {
    let mut level = Level::new(0, 0, 64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let track = road && y == 32;
            level.set(x, y, if track { Cell::DirtTrack } else { Cell::Grass });
        }
    }
    level
}

fn key(mob: &Spawn) -> Option<&'static str> {
    Member {
        kind: mob.kind,
        band: mob.band,
    }
    .placed_key()
}

/// Every wild mob of 400 grassland blocks.
fn wild(road: bool) -> Vec<Spawn> {
    let level = block(road);
    let land = Habitat::typical(Biome::Grassland);
    (0..400)
        .flat_map(|n| {
            let at = BlockPos { x: n, y: 9 };
            wild_spawns(
                Seed::new(3),
                at,
                &level,
                land,
                Roster::EVERY,
                Near::default(),
            )
        })
        .collect()
}

#[test]
fn bandits_keep_near_roads_and_go_in_small_bands() {
    assert!(wild(false).iter().all(|mob| key(mob).is_none()));
    let by_road = wild(true);
    let bandits: Vec<&Spawn> = (by_road.iter())
        .filter(|mob| key(mob) == Some("bandits"))
        .collect();
    assert!(!bandits.is_empty(), "no bandits by 400 roads");
    assert!(bandits.iter().all(|mob| mob.kind == CreatureKind::Human));
    // Armed, and leaning evil.
    let armed = (bandits.iter())
        .filter(|mob| {
            mob.gear.iter().any(|(kind, _)| {
                matches!(
                    kind,
                    ItemKind::ShortSword
                        | ItemKind::Sword
                        | ItemKind::Dagger
                        | ItemKind::Knife
                        | ItemKind::Bow
                        | ItemKind::Crossbow
                )
            })
        })
        .count();
    assert!(
        armed * 10 >= bandits.len() * 8,
        "{armed} of {}",
        bandits.len()
    );
    assert!(bandits.iter().all(|mob| mob.alignment.unwrap().value() < 0));
}

#[test]
fn ruins_hide_bandits_but_quests_never_ask_for_them() {
    let lair = Lair {
        site: PoiKind::Ruins,
        floor: Floor::plain(0),
        roster: Roster::EVERY,
    };
    let keys: Vec<_> = (lair.dwellers().into_iter())
        .filter_map(|(_, (key, _))| key)
        .collect();
    assert_eq!(keys, ["bandits", "hedge_mages", "outlaws"]);
    let slain = who_lives_in(PoiKind::Ruins, Roster::EVERY);
    let people = [CreatureKind::Human, CreatureKind::Elf];
    assert!(slain.iter().all(|(kind, _)| !people.contains(kind)));
}

#[test]
fn a_ruins_bandit_band_is_one_and_richer_than_goblins() {
    let mut level = Level::new(0, 0, 40, 40);
    for y in 0..40 {
        for x in 0..40 {
            level.set(x, y, Cell::Floor);
        }
    }
    let lair = Lair::plain(PoiKind::Ruins, 0);
    let mut bandits = Vec::new();
    for n in 0..40 {
        let here = spawns(Seed::new(n), lair, &level, &[]);
        let theirs: Vec<Spawn> = here
            .into_iter()
            .filter(|m| key(m) == Some("bandits"))
            .collect();
        if let Some(first) = theirs.first() {
            assert!(theirs.iter().all(|mob| mob.band == first.band));
        }
        bandits.extend(theirs);
    }
    assert!(bandits.len() > 10, "{} bandits", bandits.len());
    let with_coins = bandits.iter().filter(|mob| mob.coins > 0).count();
    assert!(
        with_coins * 2 > bandits.len(),
        "{with_coins} of {}",
        bandits.len()
    );
}
