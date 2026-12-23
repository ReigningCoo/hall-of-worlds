use shared::dungeon::{Cell, Level};

use super::*;

fn floored(with: Cell) -> CurrentDungeon {
    let mut level = Level::new(0, 0, 3, 3);
    level.set(0, 0, Cell::Floor);
    level.set(1, 1, with);
    CurrentDungeon {
        level,
        ..Default::default()
    }
}

#[test]
fn shadows_only_where_the_sky_is_over_some_of_the_level() {
    // Creatures cast wherever they are: underground there is nothing to draw.
    assert!(!has_sky(&floored(Cell::Floor)));
    assert!(has_sky(&floored(Cell::Grass)));
    // Beside an upper floor.
    assert!(has_sky(&floored(Cell::Air)));
}
