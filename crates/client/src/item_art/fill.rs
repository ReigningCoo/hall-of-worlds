//! Filling the picture: a model scaled up and moved so that it just leaves room for
//! its black edge, whatever size its builder made it.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::{CAMERA_AT, CAMERA_UP, Look, OUTLINE_PIXELS, Part, VIEW_WIDTH};

/// Pixels kept clear beyond the black edge.
const SPARE_PIXELS: f32 = 1.0;

/// Whether this look is made to fill its picture. Bodies stand to one scale in
/// theirs, so that short peoples look short, and what moves in a bottle is laid over
/// where its builder put it.
pub(super) fn fills(look: &Look) -> bool {
    !matches!(
        look,
        Look::Body { .. }
            | Look::Character { .. }
            | Look::Portrait(_)
            | Look::Morph(_)
            | Look::Bottle { .. }
    )
}

/// Scales and moves the parts of a picture this many cells wide and high, whose
/// longest side is `asked` pixels, to fill it.
pub(super) fn fill(parts: &mut [Part], cells: (u8, u8), asked: u32, meshes: &Assets<Mesh>) {
    let toward = CAMERA_AT.normalize();
    let up = (CAMERA_UP - toward * CAMERA_UP.dot(toward)).normalize();
    let right = up.cross(toward);
    let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for part in parts.iter() {
        let points = (meshes.get(&part.mesh)).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION));
        let Some(VertexAttributeValues::Float32x3(points)) = points else {
            continue;
        };
        let place = part.transform.to_matrix();
        for &point in points {
            let at = place.transform_point3(Vec3::from(point));
            let at = Vec2::new(at.dot(right), at.dot(up));
            low = low.min(at);
            high = high.max(at);
        }
    }
    let size = high - low;
    if size.max_element() <= f32::EPSILON {
        return;
    }
    let cells = Vec2::new(f32::from(cells.0), f32::from(cells.1));
    let clear = 2.0 * (OUTLINE_PIXELS + SPARE_PIXELS) * VIEW_WIDTH / asked as f32;
    let room = cells / cells.max_element() * VIEW_WIDTH - clear;
    let scale = (room / size.max(Vec2::splat(f32::EPSILON))).min_element();
    let middle = (low + high) / 2.0 * scale;
    let placed = Transform::from_translation(-(right * middle.x + up * middle.y))
        .with_scale(Vec3::splat(scale));
    for part in parts {
        part.transform = placed * part.transform;
    }
}
