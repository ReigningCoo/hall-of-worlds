//! Laying a patch on the drawn ground: cut along every cell's four triangles
//! (`common::DrawnGround`), so it lies flat on each of them however the
//! ground slopes, and left out where there is no ground to darken.

use bevy::prelude::*;
use shared::dungeon::Cell;
use shared::site::StairsDirection;

use super::super::CELL_SIZE;
use super::clip::clip;
use super::patch::Patch;
use crate::common::{CurrentDungeon, DrawnGround, HallBend};

/// Lifted this far over the ground, in cells: over rugs, under blood.
const LIFT: f32 = 0.021;

/// A corner of a patch as drawn; every three make a triangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Corner {
    pub(super) at: Vec3,
    /// Where in the soft picture.
    pub(super) uv: Vec2,
    pub(super) dark: f32,
}

/// The level patches are laid on.
pub(super) struct Land<'a> {
    pub(super) dungeon: &'a CurrentDungeon,
    pub(super) ground: &'a DrawnGround,
    pub(super) bend: &'a HallBend,
}

/// Lays `patch` on the ground, onto the end of `corners`.
pub(super) fn drape(patch: &Patch, land: &Land, corners: &mut Vec<Corner>) {
    let across = steps(patch.half.x, patch.soft);
    let down = steps(patch.half.y, patch.soft);
    for x in across.windows(2) {
        for y in down.windows(2) {
            let local = [(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])];
            let slice = local.map(|(x, y)| patch.middle + patch.along.rotate(Vec2::new(x, y)));
            lay(patch, &slice, land, corners);
        }
    }
}

/// Where a patch is cut along one way, so its fade is even across each piece:
/// its edge, its dark middle's sides (one line if it has none) and its edge.
fn steps(half: f32, soft: f32) -> Vec<f32> {
    let mut steps = vec![-half - soft, -half, half, half + soft];
    steps.dedup();
    steps
}

/// One piece of a patch, over every cell it reaches.
fn lay(patch: &Patch, slice: &[Vec2; 4], land: &Land, corners: &mut Vec<Corner>) {
    let low = slice.iter().copied().reduce(Vec2::min).unwrap_or_default();
    let high = slice.iter().copied().reduce(Vec2::max).unwrap_or_default();
    let (first, last) = (low.round().as_ivec2(), high.round().as_ivec2());
    for y in first.y..=last.y {
        for x in first.x..=last.x {
            let middle = Vec2::new(x as f32, y as f32);
            if !has_ground(land, middle, patch.outdoors) {
                continue;
            }
            let [nw, ne, se, sw] = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
                .map(|(x, y)| middle + Vec2::new(x, y));
            if land.ground.slopes() {
                for (a, b) in [(nw, ne), (ne, se), (se, sw), (sw, nw)] {
                    put(patch, &clip(slice, &[middle, a, b]), land, corners);
                }
            } else {
                put(patch, &clip(slice, &[nw, ne, se, sw]), land, corners);
            }
        }
    }
}

/// Adds a flat piece as a fan of triangles, facing up.
fn put(patch: &Patch, piece: &[Vec2], land: &Land, corners: &mut Vec<Corner>) {
    let Some((&first, rest)) = piece.split_first() else {
        return;
    };
    let corner = |at: Vec2| {
        let up = land.ground.height_at(at.x, at.y) + LIFT;
        let flat = Vec3::new(at.x, up, at.y) * CELL_SIZE;
        Corner {
            at: land.bend.shift(flat, CELL_SIZE),
            uv: uv_at(patch, at),
            dark: patch.dark,
        }
    };
    for pair in rest.windows(2) {
        corners.extend([corner(first), corner(pair[1]), corner(pair[0])]);
    }
}

/// Where in the soft picture a place is: its middle all over the patch's dark
/// middle, its edge where the patch ends.
fn uv_at(patch: &Patch, at: Vec2) -> Vec2 {
    // Turned back into the patch's own directions.
    let back = Vec2::new(patch.along.x, -patch.along.y);
    let local = back.rotate(at - patch.middle);
    let past = (local.abs() - patch.half).max(Vec2::ZERO) / patch.soft;
    Vec2::splat(0.5) + local.signum() * past.min(Vec2::ONE) / 2.0
}

/// Whether the cell drawn at `middle` has ground to darken: known, not water,
/// a hole or stairs down, and under the sky if `outdoors`.
fn has_ground(land: &Land, middle: Vec2, outdoors: bool) -> bool {
    let (x, y) = land.ground.origin.cell_of(middle);
    let cell = land.dungeon.level.cell(x, y);
    let gap = matches!(cell, Cell::Hole | Cell::Air | Cell::Lava) || cell.is_wet();
    let stairs = (land.dungeon.stairs.iter())
        .any(|stairs| (stairs.x, stairs.y) == (x, y) && stairs.direction == StairsDirection::Down);
    let sky = !outdoors || cell.is_outside();
    land.ground.covers(x, y) && !gap && !stairs && sky
}

#[cfg(test)]
mod tests;
