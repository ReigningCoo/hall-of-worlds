//! Distance maps that never go through cells to avoid (a denizen's own
//! traps).

use std::collections::BTreeSet;

use super::*;
use crate::creature::Size;
use crate::dungeon::{Cell, Level};

/// A corridor 1 wide from (0, 0) to (6, 0), and a way round over row 2
/// joining it at both ends.
fn corridor_with_way_round() -> Level {
    let mut level = Level::new(-1, -1, 9, 5);
    for x in 0..=6 {
        level.set(x, 0, Cell::Floor);
        level.set(x, 2, Cell::Floor);
    }
    level.set(0, 1, Cell::Floor);
    level.set(6, 1, Cell::Floor);
    level
}

#[test]
fn goes_round_an_avoided_cell() {
    let level = corridor_with_way_round();
    let plain = DistanceMap::sized(&level, Size::Medium, (6, 0));
    let avoid = BTreeSet::from([(3, 0)]);
    let round = DistanceMap::sized_avoiding(&level, Size::Medium, (6, 0), &avoid);
    assert!(round.cost((0, 0)) > plain.cost((0, 0)));
    assert_eq!(round.cost((3, 0)), None);
    // The first step from the start leads away from the corridor's trap.
    let step = round.towards(&level, (1, 0), |cell| !avoid.contains(&cell));
    let step = step.expect("a way round");
    assert_ne!((1 + step.dx(), step.dy()), (2, 0));
}

#[test]
fn nothing_avoided_is_the_plain_map() {
    let level = corridor_with_way_round();
    let plain = DistanceMap::sized(&level, Size::Medium, (6, 0));
    let none = DistanceMap::sized_avoiding(&level, Size::Medium, (6, 0), &BTreeSet::new());
    assert_eq!(plain, none);
}
