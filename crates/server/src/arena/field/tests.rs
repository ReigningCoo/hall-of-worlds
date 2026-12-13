use shared::dungeon::{Cell, Level};

use super::*;

/// A level of floor with walls where `walls` says.
fn level(width: i64, height: i64, walls: &[(i64, i64)]) -> Level {
    let mut level = Level::new(0, 0, width, height);
    for y in 0..height {
        for x in 0..width {
            let cell = if walls.contains(&(x, y)) {
                Cell::Wall
            } else {
                Cell::Floor
            };
            level.set(x, y, cell);
        }
    }
    level
}

#[test]
fn the_largest_square_goes_round_walls() {
    // A wall at (3, 3) on a 10 × 6 level: the only 6 × 6 square without it
    // is the east one, from (4, 0).
    let field = Field::largest(&level(10, 6, &[(3, 3)])).unwrap();
    assert_eq!(
        field,
        Field {
            x: 4,
            y: 0,
            side: 6
        }
    );
    assert!(!field.holds((3, 3)));
}

#[test]
fn sides_are_set_out_inside_the_field() {
    let field = Field {
        x: 10,
        y: 20,
        side: 16,
    };
    for of in [1, 3, 6] {
        for n in 0..of {
            for east in [false, true] {
                assert!(field.holds(field.place(east, n, of)));
            }
        }
    }
    let (west, east) = (field.place(false, 0, 1), field.place(true, 0, 1));
    assert!(east.0 - west.0 >= 10);
}
