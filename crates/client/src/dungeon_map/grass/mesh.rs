//! A chunk's blades as one mesh: each a tapered strip of two segments (five
//! vertices, three triangles) bending over as it rises, its root on the drawn
//! ground. Every vertex faces up, so the sight mask is read where the blade
//! stands and radiance lights it as the ground.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::super::CELL_SIZE;
use super::super::sight_lines::ATTRIBUTE_GRASS_ROOT;
use super::blades::Blade;
use crate::common::DrawnGround;

/// Shares of the height the two segments end at.
const ALONG: [f32; 3] = [0.0, 0.5, 1.0];

/// Where a blade's line is at share `t` of the way up, from its root, in
/// cells: leaning more the higher, dropping a little as it bends over.
fn along_blade(blade: &Blade, t: f32) -> Vec3 {
    let leaning = Vec2::from_angle(blade.lean) * blade.bend * blade.height * t.powf(1.5);
    let up = blade.height * t * (1.0 - 0.3 * blade.bend * t);
    Vec3::new(leaning.x, up, leaning.y)
}

/// The mesh of `blades`, placed from the drawing origin on `ground`.
pub(super) fn blades_mesh(blades: &[Blade], ground: &DrawnGround) -> Mesh {
    let count = blades.len() * 5;
    let mut positions = Vec::with_capacity(count);
    let mut along = Vec::with_capacity(count);
    let mut facing = Vec::with_capacity(count);
    let mut colours = Vec::with_capacity(count);
    let mut roots = Vec::with_capacity(count);
    let mut indices = Vec::with_capacity(blades.len() * 9);
    for blade in blades {
        let at = ground.origin.cell(blade.cell.0, blade.cell.1)
            + Vec2::new(blade.offset.0, blade.offset.1);
        let root = Vec3::new(at.x, ground.height_at(at.x, at.y), at.y);
        let side = Vec2::from_angle(blade.lean).perp();
        let side = Vec3::new(side.x, 0.0, side.y) * blade.width * 0.5;
        let first = positions.len() as u32;
        for (step, &t) in ALONG.iter().enumerate() {
            let middle = root + along_blade(blade, t);
            let colour = blade.root.lerp(blade.tip, t);
            let ends: &[f32] = if step == 2 { &[0.0] } else { &[-1.0, 1.0] };
            for &end in ends {
                let narrow = 1.0 - t;
                positions.push(((middle + side * end * narrow) * CELL_SIZE).to_array());
                along.push([t, blade.rank]);
                facing.push([blade.lean, 0.0]);
                colours.push([colour.x, colour.y, colour.z, 1.0]);
                roots.push((root * CELL_SIZE).to_array());
            }
        }
        indices.extend([0, 1, 2, 1, 3, 2, 2, 3, 4].map(|i| first + i));
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, along)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, facing)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_attribute(ATTRIBUTE_GRASS_ROOT, roots)
    .with_inserted_indices(Indices::U32(indices))
}
