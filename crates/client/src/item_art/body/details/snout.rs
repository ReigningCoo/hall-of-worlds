//! A pig's snout: a flat round disc standing on the end of it, with two nostrils in it.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::super::Triangle;
use super::face::Face;
use super::outwards;

/// The disc's size beside the end of the snout's, at its front and where it meets the
/// skin, and how thick it is, as a share of the head's length.
const FRONT: f32 = 1.16;
const BACK: f32 = 0.98;
const THICK: f32 = 0.075;
/// How far the nostrils stand off it, as a share of the head's length.
const OFF: f32 = 0.004;

/// The disc's front: a place on it, across and up in half sizes, this far back from it.
fn place(face: &Face, across: f32, up: f32, back: f32) -> Vec3 {
    let (_, wide, tall) = face.snout();
    let ahead = face.way(0.0, 0.0, 1.0);
    // Clear of the skin's own end, which swells past the head's.
    let end = face.on(face.inside(0.9), ahead).at + ahead * face.long * 0.012;
    end + face.way(1.0, 0.0, 0.0) * wide * across + face.way(0.0, 1.0, 0.0) * tall * up
        - ahead * face.long * back
}

/// The left half of the disc: its flat front, and its rim back into the skin.
pub(super) fn disc(face: &Face) -> Vec<Triangle> {
    const POINTS: usize = 6;
    let ahead = face.way(0.0, 0.0, 1.0);
    let middle = place(face, 0.0, 0.0, 0.0);
    let rim = |at: usize, size: f32, back: f32| {
        let (sin, cos) = (at as f32 / POINTS as f32 * PI).sin_cos();
        place(face, sin * size, cos * size, back)
    };
    (0..POINTS)
        .flat_map(|at| {
            let [a, b] = [at, at + 1].map(|at| rim(at, FRONT, 0.0));
            let [c, d] = [at, at + 1].map(|at| rim(at, BACK, THICK));
            let out = (a + b) / 2.0 - middle;
            [
                outwards([middle, a, b], ahead),
                outwards([a, b, d], out),
                outwards([a, d, c], out),
            ]
        })
        .collect()
}

/// The left nostril: an upright oval in the flat of the disc.
pub(super) fn nostril(face: &Face) -> Vec<Triangle> {
    let ahead = face.way(0.0, 0.0, 1.0);
    let [a, b, c, d] = [(0.42, 0.42), (0.62, 0.05), (0.42, -0.32), (0.22, 0.05)]
        .map(|(across, up)| place(face, across, up, -OFF));
    [[a, b, c], [a, c, d]]
        .map(|half| outwards(half, ahead))
        .to_vec()
}
