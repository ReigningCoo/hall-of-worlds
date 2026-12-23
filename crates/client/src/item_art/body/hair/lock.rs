//! Locks of hair: a tapering lock through ovals along a path, and a small curl.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::super::Triangle;
use super::super::shapes::loft;

const ROUND: usize = 8;
/// Around a curl, and its rings.
const CURL: (usize, usize) = (6, 3);

/// A lock along a path running up, down, forwards or back: its middle, half its width
/// from side to side and half its thickness at each place.
pub(super) fn lock(triangles: &mut Vec<Triangle>, path: &[(Vec3, f32, f32)]) {
    let rings: Vec<Vec<Vec3>> = (0..path.len())
        .map(|at| {
            let (middle, wide, thick) = path[at];
            let from = path[at.saturating_sub(1)].0;
            let to = path[(at + 1).min(path.len() - 1)].0;
            let out = Vec3::X.cross(to - from).normalize_or(Vec3::Z);
            (0..ROUND)
                .map(|point| {
                    let (sin, cos) = (point as f32 / ROUND as f32 * TAU).sin_cos();
                    middle + Vec3::X * wide * cos + out * thick * sin
                })
                .collect()
        })
        .collect();
    loft(triangles, &rings);
}

/// A ball of hair this big.
pub(super) fn curl(triangles: &mut Vec<Triangle>, middle: Vec3, half: f32) {
    let (round, rings) = CURL;
    let rings: Vec<Vec<Vec3>> = (0..rings)
        .map(|ring| {
            let (out, up) = ((ring as f32 + 0.5) / rings as f32 * PI).sin_cos();
            (0..round)
                .map(|point| {
                    let (sin, cos) = (point as f32 / round as f32 * TAU).sin_cos();
                    middle + Vec3::new(out * cos, up, out * sin) * half
                })
                .collect()
        })
        .collect();
    loft(triangles, &rings);
}
