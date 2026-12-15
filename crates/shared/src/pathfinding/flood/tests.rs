use std::collections::BTreeSet;

use super::Flood;
use crate::clearance::Footing;
use crate::creature::Size;
use crate::dungeon::{Cell, Level};
use crate::pathfinding::DistanceMap;

const MOVER: (Size, Footing) = (Size::Medium, Footing::Walks);

/// The test room with a pillar and a pool, so routes bend and jump.
fn level() -> Level {
    let mut level = Level::test_room();
    level.set(0, 0, Cell::Wall);
    level.set(1, 1, Cell::Water);
    level
}

fn cells(level: &Level) -> Vec<(i64, i64)> {
    let (min_x, min_y, width, height) = level.bounds();
    (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .collect()
}

#[test]
fn reaching_a_cell_steps_as_the_whole_map_does() {
    let level = level();
    let none = BTreeSet::new();
    let goal = (5, 2);
    let whole = DistanceMap::sized_avoiding_by(&level, MOVER, goal, &none);
    for from in cells(&level) {
        let mut flood = Flood::new(&level, MOVER, goal, &none);
        let map = flood.reach(&level, from);
        assert_eq!(map.cost(from), whole.cost(from), "{from:?}");
        assert_eq!(
            map.towards(&level, from, |_| true),
            whole.towards(&level, from, |_| true),
            "{from:?}"
        );
    }
}

#[test]
fn reaching_stops_short_and_carries_on() {
    let level = level();
    let none = BTreeSet::new();
    let goal = (5, 2);
    let whole = DistanceMap::sized_avoiding_by(&level, MOVER, goal, &none);
    let mut flood = Flood::new(&level, MOVER, goal, &none);
    // Next to the goal: the far side of the room isn't flooded yet.
    let near = flood.reach(&level, (4, 2)).clone();
    let far = cells(&level)
        .into_iter()
        .filter(|&cell| whole.cost(cell).is_some())
        .max_by_key(|&cell| whole.cost(cell))
        .unwrap();
    assert_eq!(near.cost(far), None);
    // Asked for more, the same flood goes on and agrees with the whole map.
    assert_eq!(flood.reach(&level, far).cost(far), whole.cost(far));
    assert_eq!(flood.finish(&level), &whole);
}

#[test]
fn reaching_around_a_cell_steps_away_as_the_whole_map_does() {
    let level = level();
    let none = BTreeSet::new();
    let goal = (5, 2);
    let whole = DistanceMap::sized_avoiding_by(&level, MOVER, goal, &none);
    for from in cells(&level) {
        let mut flood = Flood::new(&level, MOVER, goal, &none);
        let map = flood.reach_around(&level, from);
        assert_eq!(
            map.away(&level, from, |_| true),
            whole.away(&level, from, |_| true),
            "{from:?}"
        );
        // The cells next to it cost what they do on the whole map.
        for (dx, dy) in crate::pathfinding::DIRECTIONS {
            let next = (from.0 + dx, from.1 + dy);
            assert_eq!(map.cost(next), whole.cost(next), "{next:?} by {from:?}");
        }
    }
}
