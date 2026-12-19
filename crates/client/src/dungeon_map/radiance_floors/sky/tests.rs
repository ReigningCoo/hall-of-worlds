use shared::dungeon::{Cell, Level};

use super::Daylight;

/// Ground beside a roofed floor and lava.
fn level() -> Level {
    let mut level = Level::new(0, 0, 3, 1);
    level.set(0, 0, Cell::Ground);
    level.set(1, 0, Cell::Floor);
    level.set(2, 0, Cell::Lava);
    level
}

#[test]
fn only_open_ground_is_under_the_sky() {
    let daylight = Daylight::default();
    let level = level();
    assert!(daylight.under_sky(&level, 0, 0));
    assert!(!daylight.under_sky(&level, 1, 0));
    assert!(!daylight.under_sky(&level, 2, 0));
}

#[test]
fn in_the_open_air_liquids_are_too() {
    let daylight = Daylight {
        open_air: true,
        ..Daylight::default()
    };
    assert!(daylight.under_sky(&level(), 2, 0));
}

#[test]
fn a_town_is_under_the_sky_all_over() {
    let daylight = Daylight {
        town: true,
        ..Daylight::default()
    };
    assert!(daylight.under_sky(&level(), 1, 0));
}
