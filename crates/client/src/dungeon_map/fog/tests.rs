use bevy::prelude::*;
use shared::dungeon::{Cell, Level};

use super::draw::{WISP_SPAN, wisp_shift};
use super::field::{CellRect, FogField, Mist};
use super::slices::{HEIGHTS, covered, slices};
use super::spell::SpellFog;
use crate::common::{DrawOrigin, DrawnGround};
use crate::dungeon_map::CELL_SIZE;

/// A 4 × 3 level: the left half outside ground, the right half floor.
fn level() -> Level {
    let mut level = Level::new(0, 0, 4, 3);
    for y in 0..3 {
        for x in 0..4 {
            level.set(x, y, if x < 2 { Cell::Ground } else { Cell::Floor });
        }
    }
    level
}

fn rect(width: i64, height: i64) -> CellRect {
    CellRect {
        x: 0,
        y: 0,
        width,
        height,
    }
}

#[test]
fn the_rect_covers_the_area_within_the_level() {
    let origin = DrawOrigin::default();
    let area = (
        Vec2::splat(-5.0 * CELL_SIZE),
        Vec2::new(1.2, 1.4) * CELL_SIZE,
    );
    let over = CellRect::over(area, origin, (0, 0, 4, 3)).unwrap();
    assert_eq!(over, rect(2, 2));
    assert_eq!(over.index(1, 1), Some(3));
    assert_eq!(over.index(2, 0), None);
    let away = (Vec2::splat(50.0 * CELL_SIZE), Vec2::splat(60.0 * CELL_SIZE));
    assert_eq!(CellRect::over(away, origin, (0, 0, 4, 3)), None);
}

#[test]
fn weather_fog_lies_only_outside_and_spells_win_where_thicker() {
    let mut level = level();
    level.set_outdoor_fog(51);
    let mut spell = SpellFog::default();
    spell.lay((3, 0), shared::fog::STEAM, 10.0);
    spell.lay((0, 1), 20, 10.0);
    let outside = Mist::of(&level, &spell, (0, 0), 0.0);
    assert!((outside.thick - 0.2).abs() < 1e-6);
    assert_eq!((outside.steam, outside.spell), (0.0, 0.0));
    assert!(!Mist::of(&level, &spell, (2, 0), 0.0).is_fog());
    let steam = Mist::of(&level, &spell, (3, 0), 0.0);
    assert_eq!((steam.thick, steam.steam, steam.spell), (1.0, 1.0, 1.0));
    // A thinner cloud in the weather's fog: the weather's counts.
    assert_eq!(Mist::of(&level, &spell, (0, 1), 0.0).spell, 0.0);
    // Cleared by then.
    assert!(!Mist::of(&level, &spell, (3, 0), 11.0).is_fog());
    assert!(!Mist::of(&level, &spell, (9, 9), 0.0).is_fog());
    // Walls are never open, so no fog is drawn over them.
    assert!(outside.open);
    level.set(1, 2, Cell::Wall);
    assert!(!Mist::of(&level, &spell, (1, 2), 0.0).open);
}

#[test]
fn fog_thickens_quickly_and_clears_slowly_keeping_its_tint() {
    let steam = Mist {
        thick: 1.0,
        steam: 1.0,
        spell: 1.0,
        open: true,
    };
    let once = Mist::default().towards(steam, 0.2);
    assert!((once.thick - 0.3).abs() < 1e-6);
    assert_eq!((once.steam, once.spell), (1.0, 1.0));
    assert_eq!(once.towards(steam, 1.0).thick, 1.0);
    let clearing = steam.towards(Mist::default(), 0.5);
    assert!((clearing.thick - 0.75).abs() < 1e-6);
    assert_eq!(clearing.steam, 1.0);
    assert!(!steam.towards(Mist::default(), 3.0).is_fog());
}

#[test]
fn refitting_keeps_fog_on_cells_in_both() {
    let mut field = FogField::default();
    field.refit(Some(rect(2, 2)));
    let thick = Mist {
        thick: 0.5,
        open: true,
        ..default()
    };
    field.ease(
        |cell| {
            if cell == (1, 1) {
                thick
            } else {
                Mist::default()
            }
        },
        1.0,
    );
    field.refit(Some(CellRect {
        x: 1,
        y: 1,
        width: 2,
        height: 1,
    }));
    assert_eq!(field.mists, vec![thick, Mist::default()]);
    assert_eq!(&field.texels()[..4], &[128, 0, 0, 255]);
    field.forget();
    assert!(!field.any());
}

#[test]
fn slices_cover_fog_and_the_cells_round_it() {
    let mut field = FogField::default();
    field.refit(Some(rect(4, 3)));
    let thick = Mist {
        thick: 1.0,
        ..default()
    };
    field.ease(
        |cell| {
            if cell == (0, 0) {
                thick
            } else {
                Mist::default()
            }
        },
        1.0,
    );
    let cells = covered(&field);
    let on: Vec<_> = rect(4, 3)
        .cells()
        .zip(&cells)
        .filter(|(_, on)| **on)
        .map(|(cell, _)| cell)
        .collect();
    assert_eq!(on, vec![(0, 0), (1, 0), (0, 1), (1, 1)]);
    let mesh = slices(rect(4, 3), &cells, &DrawnGround::default()).unwrap();
    assert_eq!(mesh.count_vertices(), 4 * 4 * HEIGHTS.len());
    assert!(slices(rect(4, 3), &[false; 12], &DrawnGround::default()).is_none());
}

/// A place on the level has the same wisps whatever is drawn at the origin.
#[test]
fn wisps_stay_where_they_are_as_the_origin_moves() {
    let place = |origin: DrawOrigin| origin.cell(90_010, 40_020) * CELL_SIZE + wisp_shift(origin);
    let at = |x, y| place(DrawOrigin { x, y });
    let moved = at(90_064, 40_064) - at(90_000, 40_000);
    assert!(moved.length() < 0.01, "{moved}");
    // Over the wrap, by a whole span, which the noise fits whole.
    let wrap = 23 * WISP_SPAN;
    let over = at(wrap, 40_000) - at(wrap - 64, 40_000);
    let span = Vec2::new(WISP_SPAN as f32 * CELL_SIZE, 0.0);
    assert!((over + span).length() < 0.01, "{over}");
}
