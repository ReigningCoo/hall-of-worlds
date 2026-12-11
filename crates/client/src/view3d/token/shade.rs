//! Shading a token's base by hand: its material is unlit, so it keeps one
//! colour in sunlight, shadow and lamplight, and vertex colours darken its
//! sides so it still reads as a solid disc rather than a flat shape.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

/// How bright the sides and bottom are next to the top, in linear colour
/// (about 70% on screen).
const SIDE_SHADE: f32 = 0.45;

/// `mesh` with a vertex colour on every vertex: white where it faces up (the
/// top, in the material's own colour), `SIDE_SHADE` grey elsewhere.
pub(super) fn shade_sides(mut mesh: Mesh) -> Mesh {
    let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        return mesh;
    };
    let colours: Vec<[f32; 4]> = normals
        .iter()
        .map(|normal| {
            let shade = if normal[1] > 0.5 { 1.0 } else { SIDE_SHADE };
            [shade, shade, shade, 1.0]
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    mesh
}
