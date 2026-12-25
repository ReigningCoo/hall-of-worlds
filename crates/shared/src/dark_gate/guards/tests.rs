use std::collections::BTreeSet;

use super::*;
use crate::dark_gate::{DarkGates, PlanetGates, RECOVERY_TICKS, RESPITE_TICKS, Relit};
use crate::facing::{Cone, Field};
use crate::spot::Spot;

fn many() -> impl Iterator<Item = Guards> {
    (0..200).map(|n| Guards::new(Seed::new(n)))
}

#[test]
fn most_gates_have_a_group_and_some_a_boss_alone() {
    let loners = many().filter(|guards| guards.loner).count();
    assert!((25..80).contains(&loners), "{loners}");
    for guards in many() {
        let alone = guards.count(PLAYER_QUARTERS);
        assert_eq!(alone, if guards.loner { 1 } else { 2 });
    }
}

#[test]
fn more_come_for_more_and_companions_count_for_less() {
    let pet = PLAYER_QUARTERS + companion_quarters(CompanionKind::Pet);
    let both = pet + companion_quarters(CompanionKind::Hireling);
    for guards in many() {
        let counts = [4, pet, both, 8, 12, 24, 400].map(|quarters| guards.count(quarters));
        assert!(counts.is_sorted(), "{counts:?}");
        assert!(counts[3] > counts[0]);
        assert_eq!(counts[6], 1 + MOST_FOLLOWERS);
    }
    assert_eq!(companion_quarters(CompanionKind::Escort), 0);
}

#[test]
fn each_has_a_post_of_its_own_off_the_open_ground() {
    for guards in many() {
        let posts: BTreeSet<_> = (0..=MOST_FOLLOWERS).map(|n| guards.post(n).0).collect();
        assert_eq!(posts.len(), MOST_FOLLOWERS as usize + 1);
        for (x, y) in posts {
            let away = x.abs().max(y.abs());
            assert!((3..=FURTHEST_POST).contains(&away), "({x}, {y})");
        }
    }
}

#[test]
fn someone_behind_them_is_seen_by_none_facing_one_player() {
    for guards in many() {
        let (_, watch) = guards.post(0);
        let (ux, uy) = watch.unit();
        for far in [1, 6, 12, 20] {
            let unit = crate::facing::UNIT;
            let behind = Spot::middle_of((-ux * far / unit, -uy * far / unit));
            for slot in 0..guards.count(PLAYER_QUARTERS) {
                let (post, facing) = guards.post(slot);
                let field = Field::of(guards.kind, 0);
                let cone = Cone::new(Spot::middle_of(post), facing, field);
                assert!(!cone.sees(behind), "{guards:?}, {slot} from {far}");
            }
        }
    }
}

#[test]
fn they_are_void_with_a_boss_and_nothing_worth_having() {
    for guards in many() {
        for slot in 0..4 {
            let spawn = guards.spawn(slot, 8, (3, 4));
            assert!(spawn.void && spawn.coins == 0 && spawn.alignment.is_none());
            assert_eq!(spawn.boss.is_some(), slot == 0);
            assert_eq!((spawn.position, spawn.number), ((3, 4), slot));
            assert_eq!(spawn, guards.spawn(slot, 8, (3, 4)));
        }
        let harder = guards.spawn(0, 16, (0, 0)).attributes;
        assert_ne!(harder, guards.spawn(0, 4, (0, 0)).attributes);
    }
}

#[test]
fn a_gate_keeps_its_guards_until_it_is_restored() {
    let gates = DarkGates::new(Seed::new(7));
    let first = gates.guards(3, None, 0).expect("dark from the start");
    let PlanetGates::Dark(entrance) = gates.on_planet(3, None, 0) else {
        panic!("dark from the start");
    };
    let relit = Relit {
        entrance,
        round: 0,
        at: 50,
    };
    let at = |after: u64| gates.guards(3, Some(relit), 50 + after);
    assert_eq!(at(10), Some(first), "while it recovers");
    assert_eq!(at(RECOVERY_TICKS), None);
    let next = at(RECOVERY_TICKS + RESPITE_TICKS).expect("another is dark");
    assert_eq!(next.0, 1);
    assert_ne!(next.1, first.1);
}
