use super::super::super::building::{BuildingOptions, Plan, Rules};
use super::super::super::{Exit, Generator, Stairs};
use super::*;
use crate::dungeon::{Cell, Level};
use crate::poi::PoiKind;
use crate::rng::Seed;

/// A floor one cell deep, `.` floor and a space a hole, its stairs at `ups`
/// and `downs`.
fn floor(cells: &str, ups: &[i64], downs: &[i64]) -> SiteLevel {
    let mut level = Level::new(0, 0, cells.len() as i64, 1);
    for (x, cell) in (0..).zip(cells.chars()) {
        level.set(x, 0, if cell == '.' { Cell::Floor } else { Cell::Hole });
    }
    let stairs = |xs: &[i64], direction| {
        let stairs = xs.iter().map(|&x| Stairs {
            x,
            y: 0,
            direction,
            to: Exit::WorldMap,
        });
        stairs.collect::<Vec<_>>()
    };
    SiteLevel {
        level,
        stairs: [
            stairs(ups, StairsDirection::Up),
            stairs(downs, StairsDirection::Down),
        ]
        .concat(),
        entrance: None,
        buildings: Vec::new(),
        fields: Vec::new(),
        walls: Vec::new(),
    }
}

/// Four floors; the third's stairs up are by the second of its stairs down,
/// which only `second` may join to the way in.
fn tower(second: &str) -> Vec<SiteLevel> {
    let ground = floor("........", &[1], &[]);
    vec![
        SiteLevel {
            entrance: Some((0, 0)),
            ..ground
        },
        floor(second, &[2, 5], &[1]),
        floor("... ....", &[7], &[2, 5]),
        floor("........", &[], &[7]),
    ]
}

#[test]
fn floors_nobody_can_walk_to_are_dropped() {
    let mut floors = tower("... ....");
    drop_unreached(&mut floors);
    assert_eq!(floors.len(), 3);
    let ups = |s: &Stairs| s.direction == StairsDirection::Up;
    assert!(!floors[2].stairs.iter().any(ups), "nothing is above it");
    assert!(floors[1].stairs.iter().any(ups));
}

#[test]
fn floors_reached_by_other_stairs_stay() {
    let mut floors = tower("........");
    drop_unreached(&mut floors);
    assert_eq!(floors.len(), 4);
}

/// The current rules only ever take a ruin's top floors: those left are as
/// the first rules made them, and at least three stay if there were.
#[test]
fn the_floors_left_are_as_they_were() {
    for kind in [PoiKind::Castle, PoiKind::StoneTower] {
        let Generator::Building(options) = Generator::for_poi(kind).with_ruin(5) else {
            panic!("{kind:?} isn't a building");
        };
        let options = BuildingOptions {
            castle: None,
            ..options
        };
        for seed in 0..40 {
            let now = Plan::by(&options, Seed::new(seed), Rules::Now);
            let first = Plan::by(&options, Seed::new(seed), Rules::First);
            assert!(now.floors() <= first.floors());
            assert!(now.floors() >= first.floors().min(3));
            for index in 0..now.floors() {
                assert_eq!(now.level(index).level, first.level(index).level);
            }
        }
    }
}
