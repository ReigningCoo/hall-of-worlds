use shared::dungeon::{Cell, Level};
use shared::facing::{Cone, Field, Heading};
use shared::spot::Spot;

use super::sees;

/// Two rooms on one row, a wall between them at x 4.
fn rooms() -> Level {
    let mut level = Level::new(0, 0, 9, 3);
    for x in (1..8).filter(|x| *x != 4) {
        level.set(x, 1, Cell::Floor);
    }
    level
}

fn at(x: i64) -> Spot {
    Spot::middle_of((x, 1))
}

#[test]
fn a_shot_landing_behind_a_wall_is_not_in_sight() {
    let level = rooms();
    assert!(sees(&level, at(1), None, at(3)));
    assert!(!sees(&level, at(1), None, at(6)));
}

#[test]
fn nor_is_one_behind_the_players_back_but_one_where_they_stand_is() {
    let level = rooms();
    let narrow = Field {
        near: 0,
        half: 10,
        further: 0,
    };
    let cone = Cone::new(at(2), Heading::WEST, narrow);
    assert!(sees(&level, at(2), Some(&cone), at(1)));
    assert!(!sees(&level, at(2), Some(&cone), at(3)));
    let edge = at(2).offset(100, 0);
    assert!(sees(&level, at(2), Some(&cone), edge));
}
