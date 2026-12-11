//! Where puddles and snow can lie: some flat outside cells, each picked by a
//! hash of the cell so they stay put as others come into sight, with a patch
//! lying on the drawn ground there. The shader grows each patch by how wet or
//! snowy it is, so this mesh only changes with what is in sight.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use shared::dungeon::Cell;
use shared::rng::Seed;

use super::super::CELL_SIZE;
use crate::common::DrawnGround;

/// The share of cells with a patch.
const SHARE: f64 = 0.4;

/// A patch's half width, in cells; it grows inside that.
const HALF: f32 = 0.42;

/// How far a patch's middle may be off its cell's, in cells.
const OFF: f64 = 0.5 - HALF as f64;

/// No patch where the ground under it rises more than this (in cells): water
/// lies only where it is flat enough.
const MOST_RISE: f32 = 0.08;

/// Lifted this far over the ground, in cells, so it doesn't flicker with it
/// (as The Way Inn's mess).
const LIFT: f32 = 0.025;

/// Squares across a patch, each way: enough to follow the ground's slope.
const SQUARES: u32 = 3;

/// Whether water or snow can lie on this cell: open ground, not under trees,
/// on fences or in the shallows or mud.
pub(super) fn can_lie_on(cell: Cell) -> bool {
    cell.is_outside()
        && !matches!(cell, Cell::Tree | Cell::Fence | Cell::FieldGate)
        && !cell.is_wadeable()
}

/// The cells of `cells` that have a patch, with its middle (in cells drawn
/// from the origin, `DrawnGround::origin`) and two
/// numbers: how late it appears (0 to 1) and its shape.
pub(super) fn patches(cells: &[(i64, i64)], ground: &DrawnGround) -> Vec<(Vec2, [f32; 2])> {
    let seed = Seed::new(2);
    let mut found = Vec::new();
    for &(x, y) in cells {
        let mut rng = Seed::new(seed.at(&[x, y])).rng();
        if rng.range_f64(0.0, 1.0) >= SHARE {
            continue;
        }
        let off = Vec2::new(
            rng.range_f64(-OFF, OFF) as f32,
            rng.range_f64(-OFF, OFF) as f32,
        );
        let middle = ground.origin.cell(x, y) + off;
        let rolls = [
            rng.range_f64(0.0, 1.0) as f32,
            rng.range_f64(0.0, 1.0) as f32,
        ];
        if flat_enough(middle, ground) {
            found.push((middle, rolls));
        }
    }
    found
}

/// Whether the ground under a patch at `middle` rises less than `MOST_RISE`.
fn flat_enough(middle: Vec2, ground: &DrawnGround) -> bool {
    let heights = [
        (-1.0, -1.0),
        (1.0, -1.0),
        (-1.0, 1.0),
        (1.0, 1.0),
        (0.0, 0.0),
    ]
    .map(|(dx, dy)| ground.height_at(middle.x + dx * HALF, middle.y + dy * HALF));
    let low = heights.iter().copied().fold(f32::MAX, f32::min);
    let high = heights.iter().copied().fold(f32::MIN, f32::max);
    high - low <= MOST_RISE
}

/// The patches as one mesh: each a grid of squares on the ground, its corners
/// holding their place across the patch (-1 to 1 each way, UV 0) and the
/// patch's two numbers (UV 1).
pub(super) fn patches_mesh(patches: &[(Vec2, [f32; 2])], ground: &DrawnGround) -> Mesh {
    let mut positions = Vec::new();
    let mut across = Vec::new();
    let mut rolls = Vec::new();
    let mut indices = Vec::new();
    let side = SQUARES + 1;
    for &(middle, roll) in patches {
        let first = positions.len() as u32;
        for row in 0..side {
            for column in 0..side {
                let at = Vec2::new(column as f32, row as f32) / SQUARES as f32 * 2.0 - 1.0;
                let place = middle + at * HALF;
                let height = ground.height_at(place.x, place.y) + LIFT;
                positions.push([place.x * CELL_SIZE, height * CELL_SIZE, place.y * CELL_SIZE]);
                across.push(at.to_array());
                rolls.push(roll);
            }
        }
        for row in 0..SQUARES {
            for column in 0..SQUARES {
                let corner = first + row * side + column;
                let (right, below) = (corner + 1, corner + side);
                indices.extend_from_slice(&[corner, below, right, right, below, below + 1]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, across)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, rolls)
    .with_inserted_indices(Indices::U32(indices))
}
