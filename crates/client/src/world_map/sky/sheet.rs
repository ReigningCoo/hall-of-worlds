//! The cloud sheet's mesh: a flat grid over the window's square, relative to
//! the player, which `clouds.wesl`'s vertex shader lifts to the cloud base.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::super::terrain::ViewSquare;

/// Grid units between the sheet's vertices at most: the sky texture's points
/// are 10 apart, so the lifted sheet follows the cloud base closely.
const SPACING: f32 = 4.0;

/// The most vertices along each side.
const MOST_SIDE: usize = 129;

/// A grid over `square`, its vertices at height 0, to be lifted by the shader.
pub(super) fn sheet_mesh(square: &ViewSquare) -> Mesh {
    let segments = ((2.0 * square.half / SPACING).ceil() as usize).clamp(1, MOST_SIDE - 1);
    let side = segments + 1;
    let mut positions = Vec::with_capacity(side * side);
    for row in 0..side {
        let v = row as f32 / segments as f32 * 2.0 - 1.0;
        for column in 0..side {
            let u = column as f32 / segments as f32 * 2.0 - 1.0;
            let corner = (square.right * u + square.towards * v) * square.half;
            positions.push([corner.x, 0.0, corner.y]);
        }
    }
    let mut indices = Vec::with_capacity(segments * segments * 12);
    for row in 0..segments {
        for column in 0..segments {
            let a = (row * side + column) as u32;
            let (b, c, d) = (a + 1, a + side as u32 + 1, a + side as u32);
            // Seen from above whichever way it was wound.
            indices.extend_from_slice(&[a, b, c, a, c, d, a, c, b, a, d, c]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
}
