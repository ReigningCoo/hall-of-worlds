use bevy::prelude::*;
use shared::door::Side;
use shared::dungeon::{Cell, Level, Sight};
use shared::furniture::{Barrel, Candles, Crates, Furniture, Material, Piece, Wood};
use shared::tree::TreeStage;

use super::super::{Daylight, FixedGlows};
use super::{Blocker, against_wall, lamp_blockers};
use crate::common::{CurrentDungeon, DrawOrigin};
use crate::dungeon_map::CELL_SIZE;

/// A room of floor from 0 to 9 each way, all of it remembered, changed by
/// `change`.
fn room(change: impl Fn(&mut Level)) -> CurrentDungeon {
    let mut level = Level::new(-1, -1, 12, 12);
    for (x, y) in (0..10).flat_map(|y| (0..10).map(move |x| (x, y))) {
        level.set(x, y, Cell::Floor);
    }
    change(&mut level);
    let mut remembered = Sight::new(&level);
    for (x, y) in (0..10).flat_map(|y| (0..10).map(move |x| (x, y))) {
        remembered.insert(x, y);
    }
    CurrentDungeon {
        level,
        remembered,
        ..default()
    }
}

fn piece(at: (i64, i64), furniture: Furniture) -> Piece {
    Piece {
        at,
        size: (1, 1),
        facing: Side::South,
        material: Material::Wood(Wood::Oak),
        furniture,
    }
}

const BARREL: Furniture = Furniture::Barrel {
    barrel: Barrel::Bare,
};

fn blockers(dungeon: &CurrentDungeon, glows: &FixedGlows) -> Vec<Blocker> {
    lamp_blockers(dungeon, DrawOrigin::default(), &Daylight::default(), glows)
}

#[test]
fn a_tree_blocks_under_the_sky_but_not_its_stump() {
    let grown = room(|level| level.set(4, 4, Cell::Tree));
    let found = blockers(&grown, &FixedGlows::default());
    assert_eq!(found.len(), 1);
    assert!(found[0].under_sky);
    let width = found[0].high - found[0].low;
    assert!((width - Vec2::splat(CELL_SIZE / 4.0)).length() < 0.01);
    let felled = room(|level| {
        level.set(4, 4, Cell::Tree);
        level.set_felled(4, 4, Some(TreeStage::Stump));
    });
    assert!(blockers(&felled, &FixedGlows::default()).is_empty());
}

#[test]
fn a_barrel_blocks_and_crates_do_not() {
    let dungeon = room(|level| {
        level.place_furniture(piece((2, 2), BARREL));
        let crates = Furniture::Crates {
            crates: Crates::Two,
        };
        level.place_furniture(piece((6, 6), crates));
    });
    let found = blockers(&dungeon, &FixedGlows::default());
    assert_eq!(found.len(), 1);
    assert!(!found[0].under_sky);
}

#[test]
fn what_holds_a_light_never_blocks_it() {
    let dungeon = room(|level| {
        level.place_furniture(piece((2, 2), BARREL));
        let candles = Furniture::Candles {
            candles: Candles::Candlestick,
        };
        level.place_furniture(piece((2, 2), candles));
    });
    let candle = &shared::decor::fixed_lights(&dungeon.level)[0];
    let glows = FixedGlows(vec![(candle.cell, candle.cells, Vec3::ONE)]);
    assert!(blockers(&dungeon, &glows).is_empty());
}

#[test]
fn only_what_is_seen_or_remembered_blocks() {
    let mut dungeon = room(|level| level.set(4, 4, Cell::Tree));
    dungeon.remembered = Sight::new(&dungeon.level);
    assert!(blockers(&dungeon, &FixedGlows::default()).is_empty());
}

#[test]
fn a_piece_reaches_the_wall_behind_it_whichever_way_it_faces() {
    let (low, high) = (Vec2::ZERO, Vec2::splat(CELL_SIZE));
    let behind = |facing| {
        let (a, b) = against_wall(facing, low, high);
        assert!((b - a).min_element() > 0.0);
        match facing {
            Side::South => a.y,
            Side::North => CELL_SIZE - b.y,
            Side::East => a.x,
            Side::West => CELL_SIZE - b.x,
        }
    };
    for facing in [Side::North, Side::East, Side::South, Side::West] {
        assert_eq!(behind(facing), 0.0, "{facing:?}");
    }
}
