use shared::dungeon::{Cell, Level};

use super::lava::lava_cells;

/// A room of floor from -12 to 12 each way, walled round.
fn room() -> Level {
    let mut level = Level::new(-13, -13, 27, 27);
    for y in -12..=12 {
        for x in -12..=12 {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

/// Lava from `(x0, y0)` to `(x1, y1)`, both included.
fn pool(level: &mut Level, (x0, y0): (i64, i64), (x1, y1): (i64, i64)) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            level.set(x, y, Cell::Lava);
        }
    }
}

#[test]
fn every_lava_cell_glows_as_an_area() {
    let mut level = room();
    pool(&mut level, (0, 0), (2, 1));
    let cells = lava_cells(&level);
    assert_eq!(cells.len(), 6);
    assert!(cells.iter().all(|&(_, colour)| colour.x > colour.z));
}
