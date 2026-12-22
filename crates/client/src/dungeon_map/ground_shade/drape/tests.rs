use bevy::prelude::*;
use shared::dungeon::{Cell, Level};
use shared::relief::Relief;

use super::{Corner, LIFT, Land, drape};
use crate::common::{CurrentDungeon, DrawnGround, HallBend};
use crate::dungeon_map::CELL_SIZE;
use crate::dungeon_map::ground_shade::patch::Patch;

fn dungeon(change: impl FnOnce(&mut Level)) -> CurrentDungeon {
    let mut level = Level::new(-5, -5, 11, 11);
    for y in -5..=5 {
        for x in -5..=5 {
            level.set(x, y, Cell::Grass);
        }
    }
    change(&mut level);
    CurrentDungeon { level, ..default() }
}

fn laid(patch: &Patch, dungeon: &CurrentDungeon, ground: &DrawnGround) -> Vec<Corner> {
    let land = Land {
        dungeon,
        ground,
        bend: &HallBend::default(),
    };
    let mut corners = Vec::new();
    drape(patch, &land, &mut corners);
    corners
}

/// The ground covered, in square cells, every triangle facing up.
fn covered(corners: &[Corner]) -> f32 {
    (corners.chunks(3))
        .map(|t| {
            let up = (t[1].at - t[0].at).cross(t[2].at - t[0].at).y / 2.0;
            assert!(up > 0.0, "facing up");
            up / (CELL_SIZE * CELL_SIZE)
        })
        .sum()
}

fn patch() -> Patch {
    Patch::block(Vec2::new(0.3, -0.2), Vec2::new(0.6, 0.2), 0.4, 0.5)
}

/// It covers its whole rectangle once, solid in its middle and gone at its
/// edge.
#[test]
fn covers_its_rectangle_once_on_flat_ground() {
    let corners = laid(&patch(), &dungeon(|_| ()), &DrawnGround::default());
    assert!((covered(&corners) - 2.0 * 1.2).abs() < 1e-3);
    for corner in &corners {
        assert!((corner.at.y - LIFT * CELL_SIZE).abs() < 1e-4);
        assert!(corner.uv.min_element() >= 0.0 && corner.uv.max_element() <= 1.0);
        let out = (corner.at.xz() / CELL_SIZE - Vec2::new(0.3, -0.2)).abs();
        if (out.x - 1.0).abs() < 1e-4 {
            assert!((corner.uv.x - 0.5).abs() > 0.499, "gone at its edge");
        }
        if out.x < 0.6 {
            assert!((corner.uv.x - 0.5).abs() < 1e-3, "solid in its middle");
        }
    }
}

/// On sloping ground every corner lies on it, and so does the middle of every
/// triangle: nothing cuts through a slope or hangs over one.
#[test]
fn lies_on_sloping_ground() {
    let relief = Relief::from_fn((-6, -6, 13, 13), |x, y| {
        (x * 90 + (x * y).rem_euclid(3) * 70) as i32
    });
    let ground = DrawnGround {
        relief: Some(relief),
        ..default()
    };
    let corners = laid(&patch(), &dungeon(|_| ()), &ground);
    assert!((covered(&corners) - 2.0 * 1.2).abs() < 1e-3);
    let over = |at: Vec3| {
        let at = at / CELL_SIZE;
        at.y - ground.height_at(at.x, at.z)
    };
    for t in corners.chunks(3) {
        let middle = (t[0].at + t[1].at + t[2].at) / 3.0;
        for at in [t[0].at, t[1].at, t[2].at, middle] {
            assert!((over(at) - LIFT).abs() < 1e-3, "{at} is {} over", over(at));
        }
    }
}

/// Turned, it covers as much.
#[test]
fn turns_the_way_it_runs() {
    let turned = Patch {
        along: Vec2::from_angle(0.7),
        ..patch()
    };
    let corners = laid(&turned, &dungeon(|_| ()), &DrawnGround::default());
    assert!((covered(&corners) - 2.0 * 1.2).abs() < 1e-3);
}

/// Water and holes aren't darkened, and a crown's patch stops at a building.
#[test]
fn only_ground_is_darkened() {
    let flat = DrawnGround::default();
    let in_one_cell = Patch::block(Vec2::ZERO, Vec2::splat(0.1), 0.2, 0.5);
    for cell in [Cell::Water, Cell::Shallows, Cell::Hole, Cell::Lava] {
        let dungeon = dungeon(|level| level.set(0, 0, cell));
        assert!(laid(&in_one_cell, &dungeon, &flat).is_empty(), "{cell:?}");
    }
    let room = dungeon(|level| level.set(0, 0, Cell::Floor));
    assert!(!laid(&in_one_cell, &room, &flat).is_empty());
    let crown = Patch {
        outdoors: true,
        ..in_one_cell
    };
    assert!(laid(&crown, &room, &flat).is_empty());
}
