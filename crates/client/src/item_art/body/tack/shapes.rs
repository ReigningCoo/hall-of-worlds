//! The simple shapes tack is made of.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::Triangle;

/// A face of four corners in turn, seen from `out`.
pub(super) fn quad(triangles: &mut Vec<Triangle>, [a, b, c, d]: [Vec3; 4], out: Vec3) {
    let forward = (c - a).cross(d - b).dot(out) >= 0.0;
    for [p, q, r] in [[a, b, c], [a, c, d]] {
        triangles.push(if forward { [p, q, r] } else { [p, r, q] });
    }
}

/// The faces between two rings of points, one after another round them, seen from
/// outside them or from inside.
pub(super) fn wall([a, b]: [&[Vec3]; 2], outside: bool) -> Vec<Triangle> {
    let middle = |ring: &[Vec3]| ring.iter().sum::<Vec3>() / ring.len() as f32;
    let centre = (middle(a) + middle(b)) / 2.0;
    let up = middle(b) - middle(a);
    let mut triangles = Vec::new();
    for at in 0..a.len() {
        let next = (at + 1) % a.len();
        let corners = [a[at], a[next], b[next], b[at]];
        let out = corners.iter().sum::<Vec3>() / 4.0 - centre;
        // Only which way round it is, not how far up.
        let out = out - up * out.dot(up) / up.length_squared().max(1.0);
        quad(&mut triangles, corners, if outside { out } else { -out });
    }
    triangles
}

/// A ring closed with a flat face, seen from `out`.
pub(super) fn lid(triangles: &mut Vec<Triangle>, ring: &[Vec3], out: Vec3) {
    for pair in ring[1..].windows(2) {
        let [a, b, c] = [ring[0], pair[0], pair[1]];
        let forward = (b - a).cross(c - a).dot(out) >= 0.0;
        triangles.push(if forward { [a, b, c] } else { [a, c, b] });
    }
}

/// A box from one point to another, its half sizes across `side` and square to it.
pub(super) fn bar(triangles: &mut Vec<Triangle>, [from, to]: [Vec3; 2], side: Vec3, half: Vec2) {
    let along = (to - from).normalize_or(Vec3::Y);
    let side = (side - along * side.dot(along)).normalize_or(Vec3::X);
    let up = along.cross(side);
    let ends = [from, to].map(|at| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| at + side * half.x * x + up * half.y * y)
    });
    triangles.extend(wall([&ends[0], &ends[1]], true));
    lid(triangles, &ends[0], -along);
    lid(triangles, &ends[1], along);
}

/// How square a rounded oblong is: 1 round, less the squarer.
const SQUARE: f32 = 0.55;

/// Points round a rounded oblong with these half axes.
pub(super) fn oblong<const N: usize>(middle: Vec3, across: Vec3, along: Vec3) -> [Vec3; N] {
    std::array::from_fn(|at| {
        let (sin, cos) = ((at as f32 + 0.5) / N as f32 * TAU).sin_cos();
        let round = |v: f32| v.signum() * v.abs().powf(SQUARE);
        middle + across * round(cos) + along * round(sin)
    })
}
