//! Fingers, toes and claws: smooth tubes of few points, open at the root, which is
//! inside what they grow from, and closed to a point at the tip.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::shapes::way_at;
use super::super::{Shaped, Triangle};

/// A tube of `ROUND` points along a path of places and radii to `tip`, its rings turned
/// alike round `side`.
pub(super) fn tube<const ROUND: usize>(
    body: &mut Shaped,
    path: &[(Vec3, f32)],
    side: Vec3,
    tip: Vec3,
) {
    body.add_smooth(faces::<ROUND>(path, side, tip));
}

/// Its triangles alone.
pub(super) fn faces<const ROUND: usize>(
    path: &[(Vec3, f32)],
    side: Vec3,
    tip: Vec3,
) -> Vec<Triangle> {
    let rings: Vec<[Vec3; ROUND]> = (0..path.len())
        .map(|at| {
            let (place, radius) = path[at];
            let along = way_at(path, at);
            let across = (side - along * side.dot(along)).normalize_or(Vec3::Z);
            let other = along.cross(across);
            std::array::from_fn(|point| {
                let (sin, cos) = (point as f32 / ROUND as f32 * TAU).sin_cos();
                place + (across * cos + other * sin) * radius
            })
        })
        .collect();
    let mut triangles = Vec::with_capacity(rings.len() * ROUND * 2);
    for pair in rings.windows(2) {
        for at in 0..ROUND {
            let next = (at + 1) % ROUND;
            triangles.push([pair[0][at], pair[0][next], pair[1][next]]);
            triangles.push([pair[0][at], pair[1][next], pair[1][at]]);
        }
    }
    let last = rings[rings.len() - 1];
    triangles.extend((0..ROUND).map(|at| [last[at], last[(at + 1) % ROUND], tip]));
    triangles
}
