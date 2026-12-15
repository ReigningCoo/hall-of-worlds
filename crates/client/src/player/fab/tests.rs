use shared::door::{Side, Swing};
use shared::dungeon::{Cell, Level};

use super::*;

#[test]
fn doors_open_or_close_by_how_they_hang() {
    let mut level = Level::new(0, 0, 3, 1);
    for x in 0..3 {
        level.set(x, 0, Cell::Door);
    }
    level.set_swing(0, 0, Swing::Closed);
    level.set_swing(1, 0, Swing::Broken(Side::West));
    assert_eq!(opens(&level, (0, 0)), Some(true));
    assert_eq!(opens(&level, (1, 0)), None);
    level.set_swing(2, 0, Swing::Open(Side::West));
    assert_eq!(opens(&level, (2, 0)), Some(false));
}

#[test]
fn beside_is_the_eight_cells_round() {
    assert!(beside((5, 5), (6, 6)));
    assert!(beside((5, 5), (5, 5)));
    assert!(!beside((5, 5), (7, 5)));
}
