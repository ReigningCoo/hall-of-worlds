//! Which way round a four-cornered piece's corners go, and so which way it
//! faces and along which diagonal it is cut into triangles.

use bevy::prelude::*;

/// How much better the other diagonal must be, as a share of the piece's
/// size, so rounding never changes how a piece without a dent is cut.
const LEAST_GAIN: f32 = 1.0e-3;

/// The order to take a piece's corners in, so that its triangles, always the
/// first three corners and then the first, third and fourth, face `normal`.
///
/// The whole piece is turned by its diagonals, as the first triangle of a
/// dented one can face the other way. A dented piece is cut from its dent:
/// along the other diagonal a triangle would be turned over and the other
/// would stick out. One that crosses over itself can't be cut cleanly, so it
/// takes the diagonal with the least turned over.
pub(super) fn order(positions: [Vec3; 4], normal: Vec3) -> [usize; 4] {
    let size = (positions[2] - positions[0])
        .cross(positions[3] - positions[1])
        .dot(normal);
    let order = if size < 0.0 {
        [3, 2, 1, 0]
    } else {
        [0, 1, 2, 3]
    };
    let [a, b, c, d] = order;
    let turned = [b, c, d, a];
    let now = worst(positions, order, normal);
    let least = LEAST_GAIN * size.abs();
    if now < -least && worst(positions, turned, normal) > now + least {
        turned
    } else {
        order
    }
}

/// How far the worse of a piece's two triangles faces `normal`: below 0 if it
/// is turned over.
fn worst(positions: [Vec3; 4], order: [usize; 4], normal: Vec3) -> f32 {
    let [a, b, c, d] = order.map(|corner| positions[corner]);
    let facing = |b: Vec3, c: Vec3| (b - a).cross(c - a).dot(normal);
    facing(b, c).min(facing(c, d))
}

#[cfg(test)]
mod tests;
