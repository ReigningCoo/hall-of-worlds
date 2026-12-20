//! The fog's mesh: over every cell with fog, and the cells round it (so its
//! edge fades as the picture does between cells), `HEIGHTS.len()` flat
//! slices following the ground, each vertex's first picture coordinate its
//! slice. Built in world units on the level's drawing origin.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::super::CELL_SIZE;
use super::field::{CellRect, FogField};
use crate::common::DrawnGround;

/// The slices' heights over the ground, in cells: low over the floor, at a
/// creature's waist and head.
pub(super) const HEIGHTS: [f32; 3] = [0.12, 0.4, 0.75];

/// Which cells of the field's rectangle get slices, row by row: those with
/// fog and those beside them.
pub(super) fn covered(field: &FogField) -> Vec<bool> {
    let Some(rect) = field.rect else {
        return Vec::new();
    };
    let mut covered = vec![false; rect.len()];
    for (mist, (x, y)) in field.mists.iter().zip(rect.cells()) {
        if !mist.is_fog() {
            continue;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                if let Some(i) = rect.index(x + dx, y + dy) {
                    covered[i] = true;
                }
            }
        }
    }
    covered
}

/// The slices over the `covered` cells of `rect`, or `None` if there are
/// none.
pub(super) fn slices(rect: CellRect, covered: &[bool], ground: &DrawnGround) -> Option<Mesh> {
    let mut positions = Vec::new();
    let mut slice_of = Vec::new();
    let mut indices = Vec::new();
    for ((x, y), _) in rect.cells().zip(covered).filter(|(_, on)| **on) {
        let middle = ground.origin.cell(x, y);
        let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(dx, dy)| {
            let height = ground.corner(x + dx, y + dy);
            let at = middle + Vec2::new(dx as f32 - 0.5, dy as f32 - 0.5);
            (at * CELL_SIZE, height)
        });
        for (slice, lift) in HEIGHTS.iter().enumerate() {
            let first = positions.len() as u32;
            for (at, height) in corners {
                positions.push([at.x, (height + lift) * CELL_SIZE, at.y]);
                slice_of.push([slice as f32, 0.0]);
            }
            indices.extend([0, 2, 1, 0, 3, 2].map(|corner| first + corner));
        }
    }
    (!indices.is_empty()).then(|| {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, slice_of)
        .with_inserted_indices(Indices::U32(indices))
    })
}
