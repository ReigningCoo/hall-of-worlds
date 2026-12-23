//! The end of the face: a bare nose where the animal has one, nostrils, and the line of
//! the mouth back along the jaw.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::{Shaped, Triangle};
use super::face::{Face, Kind};
use super::{DARK, on_both, outwards, shade, snout};

/// Where the mouth's line runs: from this share of the way to the nose, how many
/// degrees below level round the head at its corner and at the nose.
fn mouth(kind: Kind) -> (f32, f32, f32) {
    match kind {
        Kind::Horse => (0.72, 38.0, 42.0),
        Kind::Camel => (0.6, 34.0, 38.0),
        Kind::Cow => (0.64, 32.0, 36.0),
        Kind::Cloven => (0.66, 32.0, 38.0),
        Kind::Pig => (0.5, 30.0, 40.0),
        Kind::Rabbit => (0.78, 36.0, 45.0),
        Kind::Bear | Kind::Hunter | Kind::Cat | Kind::Bat => (0.58, 30.0, 36.0),
        Kind::Reptile => (0.3, 26.0, 24.0),
        // Its beak's own (`beak.rs`).
        Kind::Bird => (0.6, 30.0, 30.0),
    }
}

pub(super) fn build(details: &mut Shaped, face: &Face, coat: [u8; 3]) {
    let mut add = |part: Vec<Triangle>, colour| {
        details.add_smooth(on_both(part));
        details.paint(colour);
    };
    add(lips(face), DARK);
    match face.kind {
        Kind::Horse | Kind::Camel | Kind::Reptile | Kind::Bird => {}
        Kind::Pig => add(snout::disc(face), shade(coat, 0.86)),
        Kind::Cow | Kind::Cloven | Kind::Rabbit => add(pad(face), shade(coat, 0.35)),
        Kind::Bear | Kind::Hunter | Kind::Cat | Kind::Bat => add(pad(face), DARK),
    }
    if !matches!(
        face.kind,
        Kind::Bear | Kind::Hunter | Kind::Cat | Kind::Bat | Kind::Rabbit
    ) {
        add(nostril(face), DARK);
    }
}

/// A narrow strip on the skin where the lips meet, thinning to the corner.
fn lips(face: &Face) -> Vec<Triangle> {
    const STEPS: usize = 6;
    let (from, corner, front) = mouth(face.kind);
    let rows: Vec<[Vec3; 2]> = (0..=STEPS)
        .map(|step| {
            let t = step as f32 / STEPS as f32;
            let spot = face.round(from + (0.97 - from) * t, -(corner + (front - corner) * t));
            let (_, up) = spot.along(face.way(0.0, 0.0, 1.0));
            let half = up * face.long * (0.006 + 0.007 * t);
            let on = spot.off(face.long * 0.016);
            [on + half, on - half]
        })
        .collect();
    (rows.windows(2))
        .flat_map(|pair| {
            let ([a, b], [c, d]) = (pair[0], pair[1]);
            [[a, b, d], [a, d, c]].map(|face| outwards(face, Vec3::X))
        })
        .collect()
}

/// The left half of a bare nose, over the end of the muzzle from its top.
fn pad(face: &Face) -> Vec<Triangle> {
    /// Its rim from the top round to the bottom, across and up as seen from inside.
    const RIM: [(f32, f32); 5] = [
        (0.0, 1.35),
        (0.7, 1.1),
        (0.95, 0.45),
        (0.5, -0.05),
        (0.0, -0.3),
    ];
    let from = face.inside(0.88);
    // A cow's is nearly as wide as its muzzle, a rabbit's a small one.
    let (wide, tall) = match face.kind {
        Kind::Cow => (1.7, 0.9),
        Kind::Rabbit => (0.6, 0.7),
        Kind::Cat | Kind::Bat => (0.6, 0.62),
        _ => (1.0, 1.0),
    };
    let on = |(across, up): (f32, f32), off: f32| {
        face.on(from, face.way(across * wide, up * tall, 1.0))
            .off(face.long * off)
    };
    let middle = on((0.0, 0.45), 0.034);
    let rim = RIM.map(|at| on(at, 0.017));
    let ahead = face.way(0.1, 0.2, 1.0);
    (rim.windows(2))
        .map(|pair| outwards([middle, pair[0], pair[1]], ahead))
        .collect()
}

/// The left nostril, a dark oval.
fn nostril(face: &Face) -> Vec<Triangle> {
    const POINTS: usize = 5;
    let (from, (across, up, ahead), size) = match face.kind {
        Kind::Pig => return snout::nostril(face),
        Kind::Cow => (0.86, (1.05, 0.5, 0.9), 0.042),
        Kind::Horse => (0.9, (0.9, 0.5, 0.35), 0.05),
        Kind::Camel => (0.9, (0.6, 0.75, 0.6), 0.042),
        Kind::Reptile => (0.93, (0.7, 0.8, 0.35), 0.022),
        _ => (0.86, (0.85, 0.55, 0.9), 0.04),
    };
    let spot = face.on(face.inside(from), face.way(across, up, ahead));
    let (along, square) = spot.along(face.way(0.0, 0.7, 1.0));
    let rim = |at: usize| {
        let (sin, cos) = (at as f32 / POINTS as f32 * TAU).sin_cos();
        spot.off(face.long * 0.013) + (along * cos + square * sin * 0.6) * size * face.long
    };
    (1..POINTS - 1)
        .map(|at| outwards([rim(0), rim(at), rim(at + 1)], spot.out))
        .collect()
}
