use shared::relief::{Relief, UNITS_PER_CELL};

use super::*;
use crate::minimap::grid::{LINE, Sides, colour_at, ground_colour};
use crate::minimap::projection::Projection;

fn brightness(colour: [u8; 3]) -> u32 {
    colour.iter().map(|&channel| u32::from(channel)).sum()
}

/// Ground rising a cell of height every cell towards `(east, south)`.
fn tilted((east, south): (i64, i64)) -> DrawnGround {
    let units = i64::from(UNITS_PER_CELL);
    DrawnGround {
        relief: Some(Relief::from_fn((0, 0, 5, 5), |x, y| {
            ((x * east + y * south) * units) as i32
        })),
        reference: 0,
        land: None,
        origin: Default::default(),
    }
}

fn north_up() -> Light {
    Light::for_view(Projection::NORTH_UP.0, Projection::NORTH_UP.1)
}

/// A 5 × 5 level of `cell`, with a wall at (2, 2).
fn level_of(cell: Cell) -> Level {
    let mut level = Level::new(0, 0, 5, 5);
    for y in 0..5 {
        for x in 0..5 {
            level.set(x, y, cell);
        }
    }
    level.set(2, 2, Cell::Wall);
    level
}

#[test]
fn flat_ground_keeps_its_colour_exactly() {
    let flat = DrawnGround::default();
    let level = level_of(Cell::Grass);
    let colour = ground_colour(Cell::Grass);
    for ground in [&flat, &tilted((0, 0))] {
        let shading = Shading {
            ground,
            light: north_up(),
        };
        assert_eq!(shading.slope(1, 1), [0.0, 0.0]);
        let look = shading.look(CellLook::Floor(colour), &level, 1, 1);
        assert_eq!(look, CellLook::Floor(colour));
    }
}

#[test]
fn the_slope_comes_from_the_cells_corners() {
    let ground = tilted((1, -2));
    let shading = Shading {
        ground: &ground,
        light: north_up(),
    };
    assert_eq!(shading.slope(1, 1), [1.0, -2.0]);
    // Beyond the ground that is known, flat.
    assert_eq!(shading.slope(9, 9), [0.0, 0.0]);
}

#[test]
fn ground_facing_the_top_left_is_lighter_and_away_darker() {
    let level = level_of(Cell::Ground);
    let colour = ground_colour(Cell::Ground);
    let shaded = |rising: (i64, i64)| {
        let ground = tilted(rising);
        let shading = Shading {
            ground: &ground,
            light: north_up(),
        };
        match shading.look(CellLook::Floor(colour), &level, 1, 1) {
            CellLook::Floor(shaded) => shaded,
            look => panic!("{look:?}"),
        }
    };
    // Rising to the south-east faces the light; to the north-west, away.
    assert!(brightness(shaded((1, 1))) > brightness(colour));
    assert!(brightness(shaded((-1, -1))) < brightness(colour));
}

#[test]
fn the_screens_top_left_is_lit_however_the_map_is_turned() {
    let level = level_of(Cell::Ground);
    let colour = ground_colour(Cell::Ground);
    // A quarter turn: the picture's right is south and its down west, so its
    // top-left is to the north-east, and ground rising south-west faces it.
    let turned = Projection {
        centre: (0.0, 0.0),
        middle: (0.0, 0.0),
        units_per_pixel: 0.1,
        right: (0.0, 1.0),
        down: (-1.0, 0.0),
    };
    let ground = tilted((-1, 1));
    let shading = Shading {
        ground: &ground,
        light: turned.light(),
    };
    let CellLook::Floor(lit) = shading.look(CellLook::Floor(colour), &level, 1, 1) else {
        panic!("not a floor");
    };
    assert!(brightness(lit) > brightness(colour));
}

#[test]
fn water_lava_holes_and_ice_stay_flat() {
    let ground = tilted((1, 1));
    let shading = Shading {
        ground: &ground,
        light: north_up(),
    };
    for cell in [
        Cell::Water,
        Cell::Shallows,
        Cell::Ice,
        Cell::Lava,
        Cell::Hole,
    ] {
        let look = CellLook::Floor(ground_colour(cell));
        assert_eq!(shading.look(look, &level_of(cell), 1, 1), look, "{cell:?}");
    }
}

#[test]
fn walls_doors_and_grid_lines_keep_their_ink_and_cut_corners_are_shaded() {
    let ground = tilted((1, 1));
    let shading = Shading {
        ground: &ground,
        light: north_up(),
    };
    let level = level_of(Cell::Ground);
    let colour = ground_colour(Cell::Ground);
    let door = CellLook::Door { east_west: true };
    assert_eq!(shading.look(door, &level, 2, 2), door);
    let sides = Sides {
        north: true,
        cut: [Some(colour), None, None, None],
        ..Default::default()
    };
    let CellLook::Wall(shaded) = shading.look(CellLook::Wall(sides), &level, 2, 2) else {
        panic!("not a wall");
    };
    assert!(shaded.north);
    assert_eq!(shaded.cut[0], Some(shading.colour(colour, 3, 2)));
    assert_ne!(shaded.cut[0], Some(colour));
    assert_eq!(shaded.cut[1..], [None, None, None]);
    // The grid line round a shaded floor stays the same grey.
    let CellLook::Floor(lit) = shading.look(CellLook::Floor(colour), &level, 1, 1) else {
        panic!("not a floor");
    };
    assert_eq!(colour_at(CellLook::Floor(lit), 0.5, 0.0, 0.05), Some(LINE));
}
