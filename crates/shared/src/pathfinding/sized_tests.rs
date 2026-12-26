//! Routes by size, straightened to any angle.

use super::*;
use crate::clearance::{RoomMap, check_segment};
use crate::creature::Size;
use crate::door::{Side, Swing};
use crate::dungeon::{Cell, Level};
use crate::movement::{Gait, LevelWay};
use crate::spot::Spot;

fn room(r: i64) -> Level {
    let mut level = Level::new(-r - 1, -r - 1, 2 * r + 3, 2 * r + 3);
    for y in -r..=r {
        for x in -r..=r {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

fn m(x: i64, y: i64) -> Spot {
    Spot::middle_of((x, y))
}

fn flat(level: &Level) -> LevelWay<'_> {
    LevelWay {
        level,
        relief: None,
        terrain: None,
        gait: Gait::UNSKILLED,
    }
}

fn route(level: &Level, size: Size, from: Spot, to: Spot) -> SizedPath {
    let rooms = RoomMap::new(level, size);
    let path = find_sized_path(&flat(level), &rooms, from, to, None, |_, _| true);
    for pair in path.spots.windows(2) {
        assert!(
            check_segment(level, size, pair[0], pair[1]).is_some(),
            "{pair:?}"
        );
    }
    path
}

/// A wall north–south at `x = 0`, with an open door at `(0, 3)`.
fn walled() -> Level {
    let mut level = room(4);
    for y in -4..=4 {
        level.set(0, y, Cell::Wall);
    }
    level.set(0, 3, Cell::Door);
    level.set_swing(0, 3, Swing::Open(Side::East));
    level
}

#[test]
fn across_open_floor_in_one_line() {
    let level = room(5);
    let (from, to) = (m(-3, -2).offset(17, -40), m(4, 1).offset(-33, 90));
    let path = route(&level, Size::Medium, from, to);
    assert!(path.reached);
    assert_eq!(path.spots, vec![from, to]);
    assert_eq!(path.cost, from.distance(to));
}

#[test]
fn through_a_door_by_size() {
    let level = walled();
    let (from, to) = (m(-3, -3), m(3, -3));
    let medium = route(&level, Size::Medium, from, to);
    assert!(medium.reached);
    assert!(medium.spots.len() >= 4, "{:?}", medium.spots);
    let large = route(&level, Size::Large, from, to);
    assert!(large.reached);
    assert!(large.cost > medium.cost, "Large squeezes through the door");
    let giant = route(&level, Size::Giant, m(-2, 0), m(2, 0));
    assert!(!giant.reached, "Giant never fits through a door");
    // A closed door stops everyone.
    let mut shut = walled();
    shut.set_swing(0, 3, Swing::Closed);
    assert!(!route(&shut, Size::Tiny, from, to).reached);
}

#[test]
fn routes_jump_a_stream() {
    let mut level = room(3);
    for y in -3..=3 {
        level.set(0, y, Cell::Water);
    }
    let path = route(&level, Size::Medium, m(-2, -1), m(2, 1));
    assert!(path.reached);
    let jumps = path
        .spots
        .windows(2)
        .filter(|pair| {
            check_segment(&level, Size::Medium, pair[0], pair[1])
                .unwrap()
                .jumped
                .is_some()
        })
        .count();
    assert_eq!(jumps, 1);
}

#[test]
fn routes_are_the_same_every_time() {
    let level = walled();
    let a = route(&level, Size::Small, m(-4, 4), m(4, -4));
    let b = route(&level, Size::Small, m(-4, 4), m(4, -4));
    assert_eq!(a, b);
    assert!(a.reached);
}

#[test]
fn nowhere_to_start() {
    let level = walled();
    let path = route(&level, Size::Medium, m(0, 0), m(3, 0));
    assert_eq!(path, SizedPath::default());
}

#[test]
fn distance_maps_by_size() {
    // Two rooms, five cells square, with an open doorway between them.
    let mut level = Level::new(-6, -3, 13, 7);
    for y in -2..=2 {
        for x in -5..=5 {
            level.set(x, y, if x == 0 { Cell::Wall } else { Cell::Floor });
        }
    }
    level.set(0, 0, Cell::Door);
    level.set_swing(0, 0, Swing::Open(Side::East));
    let goal = (3, 0);
    let medium = DistanceMap::to(&level, goal);
    let large = DistanceMap::sized(&level, Size::Large, goal);
    let giant = DistanceMap::sized(&level, Size::Giant, goal);
    let from = (-3, 0);
    // Large squeezes through, so it takes longer; a Giant never does.
    assert!(large.cost(from).unwrap() > medium.cost(from).unwrap());
    assert_eq!(giant.cost(from), None);
    assert!(giant.cost((4, 0)).is_some());
    assert!(large.towards(&level, from, |_| true).is_some());
}

/// Grass round a tree at `(0, 0)`.
fn tree_in_grass() -> Level {
    let mut level = room(4);
    for y in -4..=4 {
        for x in -4..=4 {
            level.set(x, y, Cell::Grass);
        }
    }
    level.set(0, 0, Cell::Tree);
    level
}

/// From beside a trunk inside its cell (whose middle has no room), routes
/// start at the neighbours a straight walk reaches, either way round.
#[test]
fn from_beside_a_trunk_inside_its_cell() {
    let level = tree_in_grass();
    let rooms = RoomMap::new(&level, Size::Medium);
    assert!(!rooms.has_room(0, 0));
    let beside = m(0, 0).offset(-115, -14);
    for goal in [m(3, 0), m(-3, 0), m(2, 3), m(0, -3)] {
        let path = route(&level, Size::Medium, beside, goal);
        assert!(path.reached, "{goal:?}");
        assert_eq!(path.spots.first(), Some(&beside));
        assert_eq!(path.spots.last(), Some(&goal));
        assert!(!path.spots.contains(&m(0, 0)), "{:?}", path.spots);
    }
}

#[test]
fn a_route_from_deep_water_goes_ashore_first() {
    let mut level = room(6);
    for x in -4..=4 {
        for y in -6..=6 {
            level.set(x, y, Cell::Water);
        }
    }
    // Four cells from either side.
    let from = m(1, 0).offset(20, -30);
    let path = route(&level, Size::Medium, from, m(6, 2));
    assert!(path.reached, "{:?}", path.spots);
    assert_eq!(path.spots.last(), Some(&m(6, 2)));
    // Never into it from dry land.
    let across = route(&level, Size::Medium, m(6, 0), m(-6, 0));
    assert!(!across.reached);
}

/// The nearest ground may have no way on: the shore is swum to instead, from
/// two cells off the islet and from right beside it.
#[test]
fn a_route_from_deep_water_passes_an_islet_by() {
    let mut level = room(7);
    for x in -4..=4 {
        for y in -7..=7 {
            level.set(x, y, Cell::Water);
        }
    }
    level.set(0, 2, Cell::Floor);
    for from in [m(0, 0), m(0, 1)] {
        let path = route(&level, Size::Medium, from, m(6, 0));
        assert!(path.reached, "{:?}", path.spots);
        assert!(!path.spots.contains(&m(0, 2)), "{:?}", path.spots);
        // The islet itself can still be gone to.
        let islet = route(&level, Size::Medium, from, m(0, 2));
        assert_eq!(islet.spots, vec![from, m(0, 2)]);
    }
}

/// Exactly in line with the shore asked for too, and every piece of the way is
/// as legal as the whole: nobody is left standing on the islet.
#[test]
fn a_route_from_deep_water_goes_round_an_islet_in_line() {
    let mut level = room(7);
    for x in -4..=4 {
        for y in -7..=7 {
            level.set(x, y, Cell::Water);
        }
    }
    level.set(2, 0, Cell::Floor);
    for from in [m(0, 0), m(1, 0)] {
        let path = route(&level, Size::Medium, from, m(6, 0));
        assert!(path.reached, "{:?}", path.spots);
        for leg in path.spots.windows(2) {
            for cell in crate::clearance::cells_passed(leg[0], leg[1]) {
                assert_ne!(cell.cell(), (2, 0), "{:?}", path.spots);
            }
        }
        assert!(!path.spots.contains(&m(2, 0)), "{:?}", path.spots);
    }
}
