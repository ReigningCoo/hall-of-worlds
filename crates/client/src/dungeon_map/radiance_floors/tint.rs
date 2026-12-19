//! On Radiance, the lit faces' vertex colours keep only their own tint and
//! shading: radiance brings all their light, the outside's included
//! (radiance cascades plan PR 5). PR 7 builds the vertex colours as tint
//! alone and drops this.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use shared::dungeon::Level;

use super::super::CELL_SIZE;
use super::super::drawn::cell_of;
use super::super::mesh::{LightGrid, with_ambient};
use super::LIT;
use crate::common::DrawOrigin;

/// Divides each lit vertex's colour by `all` the light at its grid corner, as
/// it was built (`corner_light`; walls blend their corners, which this
/// follows closely enough), leaving its tint and shading.
pub(in crate::dungeon_map) fn leave_tint(
    solid: &mut [Mesh],
    (level, origin): (&Level, DrawOrigin),
    all: &LightGrid,
) {
    for (surface, takes) in LIT {
        let Some(mesh) = solid.get_mut(surface.index()) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(places)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        let lights: Vec<Option<Vec3>> = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
            Some(VertexAttributeValues::Float32x3(normals)) => places
                .iter()
                .zip(normals)
                .map(|(place, normal)| {
                    let at = Vec3::from_array(*place);
                    let taken = takes.takes(Vec3::from_array(*normal));
                    taken.then(|| light_at(all, (level, origin), at))
                })
                .collect(),
            _ => continue,
        };
        let Some(VertexAttributeValues::Float32x4(colours)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        else {
            continue;
        };
        for (colour, light) in colours.iter_mut().zip(lights) {
            if let Some(light) = light {
                for (channel, by) in colour.iter_mut().zip(light.to_array()) {
                    *channel /= by;
                }
            }
        }
    }
}

/// The light on top of the ambient at a vertex's grid corner, as
/// `corner_light` reads it when the mesh is built.
fn light_at(grid: &LightGrid, (level, origin): (&Level, DrawOrigin), at: Vec3) -> Vec3 {
    let corner = cell_of(origin, at + Vec3::new(0.5, 0.0, 0.5) * CELL_SIZE);
    corner_at(grid, level, corner)
}

/// The light at a grid corner on top of the ambient: the open cells round
/// it, or the cell south-east of it.
fn corner_at(grid: &LightGrid, level: &Level, (x, y): (i64, i64)) -> Vec3 {
    with_ambient(grid.corner(level, x, y).unwrap_or(grid.at(x, y)))
}
