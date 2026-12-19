//! On Radiance, the lit floors' baked light keeps only what comes from
//! outside (daylight, moonlight, what spills in, windows' glow): radiance
//! adds the lamps' and fires' light on top in the shader, as it doesn't have
//! the outside's yet (radiance cascades plan PR 5).

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use shared::dungeon::Level;

use super::super::CELL_SIZE;
use super::super::drawn::cell_of;
use super::super::mesh::{LightGrid, with_ambient};
use super::LIT;
use crate::common::DrawOrigin;

/// Scales each lit floor vertex's colour from `all` the light to only the
/// `outdoor` part, read at its grid corner as it was built (`corner_light`).
pub(in crate::dungeon_map) fn keep_outdoor(
    solid: &mut [Mesh],
    (level, origin): (&Level, DrawOrigin),
    all: &LightGrid,
    outdoor: &LightGrid,
) {
    for surface in LIT {
        let Some(mesh) = solid.get_mut(surface.index()) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(places)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        let places = places.clone();
        let Some(VertexAttributeValues::Float32x4(colours)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        else {
            continue;
        };
        for (place, colour) in places.iter().zip(colours.iter_mut()) {
            let at = Vec3::from_array(*place);
            let corner = cell_of(origin, at + Vec3::new(0.5, 0.0, 0.5) * CELL_SIZE);
            let cell = cell_of(origin, at);
            let light = |grid: &LightGrid| {
                with_ambient(
                    grid.corner(level, corner.0, corner.1)
                        .unwrap_or(grid.at(cell.0, cell.1)),
                )
            };
            let by = light(outdoor) / light(all);
            for (channel, scale) in colour.iter_mut().zip(by.to_array()) {
                *channel *= scale;
            }
        }
    }
}
