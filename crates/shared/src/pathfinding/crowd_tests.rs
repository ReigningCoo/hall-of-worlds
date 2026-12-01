//! Routes going round people who aren't enemies, and squeezing past them only
//! where there is no reasonable way round.

use super::*;
use crate::clearance::{Crowding, Other, RoomMap, passes_through};
use crate::creature::Size;
use crate::dungeon::{Cell, Level};
use crate::movement::{Gait, LevelWay};
use crate::spot::Spot;

fn m(x: i64, y: i64) -> Spot {
    Spot::middle_of((x, y))
}

/// Floor on every cell from `(-w, -h)` to `(w, h)`.
fn floor(w: i64, h: i64) -> Level {
    let mut level = Level::new(-w - 1, -h - 1, 2 * w + 3, 2 * h + 3);
    for y in -h..=h {
        for x in -w..=w {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

fn someone(x: i64, y: i64) -> Other {
    Other {
        at: m(x, y),
        size: Size::Medium,
        crowding: Crowding::Squeeze,
    }
}

fn route(level: &Level, from: Spot, to: Spot, others: &[Other]) -> SizedPath {
    let way = LevelWay {
        level,
        relief: None,
        terrain: None,
        gait: Gait::UNSKILLED,
    };
    let rooms = RoomMap::new(level, Size::Medium);
    find_sized_path_among(&way, &rooms, (from, to), others, None, |_, _| true)
}

fn goes_through(path: &SizedPath, others: &[Other]) -> bool {
    path.spots
        .windows(2)
        .any(|pair| passes_through(Size::Medium, pair[0], pair[1], others))
}

#[test]
fn a_route_goes_round_someone_standing_in_the_way() {
    let level = floor(5, 3);
    let others = [someone(0, 0)];
    let (from, to) = (m(-4, 0), m(4, 0));
    let alone = route(&level, from, to, &[]);
    assert!(goes_through(&alone, &others), "straight through when alone");
    let path = route(&level, from, to, &others);
    assert!(path.reached);
    assert!(!goes_through(&path, &others), "{:?}", path.spots);
}

#[test]
fn a_route_squeezes_past_someone_in_a_corridor() {
    let mut level = floor(5, 1);
    for x in -5..=5 {
        level.set(x, -1, Cell::Wall);
        level.set(x, 1, Cell::Wall);
    }
    let others = [someone(0, 0)];
    let path = route(&level, m(-4, 0), m(4, 0), &others);
    assert!(path.reached, "never stopped by someone who isn't an enemy");
    assert!(goes_through(&path, &others));
}

#[test]
fn a_long_way_round_is_not_taken() {
    // A wall across with a doorway in the middle, where someone stands, and
    // another gap at its far end: through them is quicker than the long way.
    let mut level = floor(8, 3);
    for x in -8..=7 {
        if x != 0 {
            level.set(x, 0, Cell::Wall);
        }
    }
    let others = [someone(0, 0)];
    let path = route(&level, m(0, -2), m(0, 2), &others);
    assert!(path.reached);
    assert!(goes_through(&path, &others), "{:?}", path.spots);
}

#[test]
fn going_round_people_is_deterministic() {
    let level = floor(6, 4);
    let others = [someone(0, 0), someone(1, 1), someone(-2, -1)];
    let a = route(&level, m(-5, 0), m(5, 1), &others);
    let b = route(&level, m(-5, 0), m(5, 1), &others);
    assert_eq!(a, b);
}
