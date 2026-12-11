//! Vertex colours from light, corner light, and faces towards the camera.

use super::super::AMBIENT_LIGHT;
use super::super::walls::Scene;
use bevy::prelude::*;

/// A vertex colour: `light` on top of the dull ambient light.
pub fn with_ambient(light: Vec3) -> Vec3 {
    AMBIENT_LIGHT + (Vec3::ONE - AMBIENT_LIGHT) * light
}

/// The light at the grid corner nearest a drawn vertex's (x, z) position.
pub(in crate::dungeon_map) fn corner_light(scene: &Scene, position: Vec3) -> Option<Vec3> {
    // Cell (x, y)'s north-west corner is half a cell up and left of its middle.
    let (x, y) = scene.cell_of(position + Vec3::new(0.5, 0.0, 0.5) * super::super::CELL_SIZE);
    scene.light.corner(scene.level, x, y)
}

// Whether a wall side (centred on `centre`, facing `normal`) faces the
/// camera at `camera`: the camera is in front of the side's plane. Measured
/// from the camera's real position (not just the way it looks), so a side
/// square-on to the view turns away only once the camera passes its plane.
pub fn faces_camera(centre: Vec3, normal: Vec3, camera: Vec3) -> bool {
    normal.dot(camera - centre) >= 0.0
}
