use std::collections::BTreeSet;

use super::*;
use crate::door::{Side, Swing, reach_without};
use crate::dungeon::Cell;
use crate::furniture::{Furniture, Material, Piece, Wood};
use crate::id::stand_ins;
use crate::poi::PoiKind;
use crate::trap::{Device, LINK_CELLS, MOST_IN_SEQUENCE, SafetyKind, sequence};

/// Two 14 × 12 rooms joined by a corridor 8 long with a shut door in it,
/// a small chest in the east room, starting at the west room's corner.
fn level() -> Level {
    let mut level = Level::new(0, 0, 40, 14);
    for y in 1..13 {
        for x in 1..15 {
            level.set(x, y, Cell::Floor);
        }
        for x in 25..39 {
            level.set(x, y, Cell::Floor);
        }
    }
    for x in 15..25 {
        level.set(x, 6, Cell::Floor);
    }
    level.set(20, 6, Cell::Door);
    level.set_swing(20, 6, Swing::Closed);
    level.place_furniture(Piece {
        at: (37, 1),
        size: (1, 1),
        facing: Side::South,
        material: Material::Wood(Wood::Oak),
        furniture: Furniture::Chest {
            chest: crate::chest::Chest::Small,
        },
    });
    level
}

const STARTS: [(i64, i64); 1] = [(1, 1)];

fn kobolds(n: u32) -> Vec<Denizen> {
    (0..n)
        .map(|number| Denizen {
            number,
            kind: CreatureKind::Kobold,
            at: (27 + i64::from(number), 10),
        })
        .collect()
}

fn placed(seed: u64, site: TrapSite, denizens: &[Denizen]) -> Placed {
    let level = level();
    let reach = reach_without(&level, &STARTS, &BTreeSet::new());
    let ground = TrapGround {
        level: &level,
        starts: &STARTS,
        reach: &reach,
        from_way_in: &reach,
        has_below: false,
    };
    place_traps(
        Seed::new(seed),
        (site, 0),
        &ground,
        denizens,
        &mut stand_ins(),
    )
}

fn many(site: TrapSite, denizens: &[Denizen]) -> Vec<Placed> {
    (0..200).map(|seed| placed(seed, site, denizens)).collect()
}

#[test]
fn towns_farms_and_huts_have_no_traps() {
    for kind in [
        PoiKind::Town,
        PoiKind::Hamlet,
        PoiKind::Farm,
        PoiKind::HerbalistHut,
    ] {
        assert_eq!(base_traps(TrapSite::Poi(kind)), None);
        for p in many(TrapSite::Poi(kind), &kobolds(6)).iter().take(20) {
            assert!(p.traps.is_empty());
        }
    }
}

#[test]
fn the_same_seed_places_the_same_traps() {
    let site = TrapSite::Poi(PoiKind::RockCave);
    assert_eq!(placed(7, site, &kobolds(4)), placed(7, site, &kobolds(4)));
}

#[test]
fn kobolds_mean_more_traps() {
    let site = TrapSite::Poi(PoiKind::Ruins);
    let level = level();
    let none = trap_count(site, &level, &[]);
    let some = trap_count(site, &level, &kobolds(5));
    assert!(some > none, "{some} > {none}");
    assert!(some <= MOST_TRAPS);
    assert_eq!(trap_count(TrapSite::QuestDungeon, &level, &[]), 2);
}

#[test]
fn ground_traps_are_reachable_apart_and_away_from_the_way_in() {
    let level = level();
    for p in many(TrapSite::Poi(PoiKind::RockCave), &kobolds(5)) {
        let ground: Vec<(i64, i64)> = (p.traps.iter())
            .filter(|t| t.at.mount() == crate::trap::Mount::Ground)
            .map(|t| (i64::from(t.at.cell().0), i64::from(t.at.cell().1)))
            .collect();
        for &(x, y) in &ground {
            assert!(level.is_walkable(x, y) && !level.is_opening(x, y));
            assert!((x - 1).abs().max((y - 1).abs()) >= 3, "{x},{y}");
        }
    }
}

#[test]
fn doors_and_chests_are_sometimes_trapped() {
    let all = many(TrapSite::Poi(PoiKind::Castle), &kobolds(3));
    let traps = all.iter().flat_map(|p| p.traps.iter());
    let doors = traps
        .clone()
        .filter(|t| t.at == TrapAt::Door { x: 20, y: 6 });
    let chests = traps.filter(|t| t.at == TrapAt::Chest { x: 37, y: 1 });
    assert!(doors.count() > 0);
    assert!(chests.count() > 0);
}

#[test]
fn sequences_keep_to_the_links_limits() {
    for p in many(TrapSite::Poi(PoiKind::RockCave), &kobolds(8)) {
        for trap in &p.traps {
            for next in &trap.links.next {
                let to = p
                    .traps
                    .iter()
                    .find(|t| t.id == *next)
                    .expect("linked to a trap");
                let (a, b) = (trap.at.cell(), to.at.cell());
                assert!(a.0.abs_diff(b.0).max(a.1.abs_diff(b.1)) <= LINK_CELLS);
            }
            let steps = sequence(trap.id, |id| {
                p.traps.iter().find(|t| t.id == id).map(|t| &t.links)
            });
            assert!(steps.iter().map(Vec::len).sum::<usize>() <= MOST_IN_SEQUENCE);
        }
    }
    let triggers = many(TrapSite::Poi(PoiKind::RockCave), &kobolds(8))
        .into_iter()
        .flat_map(|p| p.traps)
        .filter(|t| matches!(t.piece, TrapPiece::Trigger(_)))
        .count();
    assert!(triggers > 0);
}

#[test]
fn every_lock_safety_has_its_key_with_a_reachable_mob() {
    let denizens = kobolds(4);
    let mut locks = 0;
    for p in many(TrapSite::Poi(PoiKind::Fort), &denizens) {
        for trap in &p.traps {
            let Some(safety) = trap.safety else { continue };
            if let SafetyKind::Lock(lock) = safety.kind {
                locks += 1;
                let (_, holder) = p.keys.iter().find(|(id, _)| *id == lock).expect("a key");
                assert!(denizens.iter().any(|d| d.number == *holder));
            }
        }
        assert!(p.keys.iter().all(|(lock, _)| {
            p.traps
                .iter()
                .any(|t| t.safety.is_some_and(|s| s.kind == SafetyKind::Lock(*lock)))
        }));
    }
    assert!(locks > 0);
}

#[test]
fn poison_only_on_coatable_devices_and_arrows_in_arrow_traps() {
    let mut poisoned = 0;
    for p in many(TrapSite::Poi(PoiKind::StoneTower), &kobolds(5)) {
        for trap in &p.traps {
            let TrapPiece::Device(device) = trap.piece else {
                assert!(trap.coating.is_none());
                continue;
            };
            if trap.coating.is_some() {
                poisoned += 1;
                assert!(device.coatable());
            }
            if device == Device::ArrowTrap {
                assert!((6..=12).contains(&trap.arrows));
            }
            if let TrapAt::Wall { wall, .. } = trap.at {
                assert!(level().is_wall(i64::from(wall.0), i64::from(wall.1)));
            }
            assert!(trap.catches_players() && trap.hidden != (device == Device::Caltrops));
        }
    }
    assert!(poisoned > 0);
}

/// With the door locked, and other stairs coming up beyond it: the kobolds
/// there set traps, but carry none of their keys.
#[test]
fn no_key_is_carried_only_beyond_the_way_in() {
    let level = level();
    let locked = BTreeSet::from([(20, 6)]);
    let starts = [(1, 1), (37, 11)];
    let reach = reach_without(&level, &starts, &locked);
    let from_way_in = reach_without(&level, &STARTS, &locked);
    let beyond = kobolds(5);
    assert!(beyond.iter().all(|kobold| reach.contains(&kobold.at)));
    let ground = TrapGround {
        level: &level,
        starts: &starts,
        reach: &reach,
        from_way_in: &from_way_in,
        has_below: false,
    };
    let site = (TrapSite::Poi(PoiKind::RockCave), 0);
    let keys = |denizens: &[Denizen]| -> BTreeSet<u32> {
        (0..200)
            .flat_map(|seed| {
                place_traps(Seed::new(seed), site, &ground, denizens, &mut stand_ins()).keys
            })
            .map(|(_, holder)| holder)
            .collect()
    };
    assert_eq!(keys(&beyond), BTreeSet::new());
    let mut both = beyond;
    both.push(Denizen {
        number: 9,
        kind: CreatureKind::Kobold,
        at: (5, 5),
    });
    assert_eq!(keys(&both), BTreeSet::from([9]));
}
