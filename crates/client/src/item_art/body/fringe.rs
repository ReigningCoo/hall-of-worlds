//! A fringe (`shared::body::Parts::fringe`): long shaggy hair over the brow, as a
//! highland cow's, in the coat's colour: on an animal, pointed locks falling over the
//! eyes; on any other head, overlapping lumps across the forehead.

use bevy::prelude::*;
use shared::body::{HeadShape, Layout};

use super::{HeadAxes, Triangle, blob, crown};

/// Where each lock on an animal falls: across, in half widths of the skull, how long it
/// is and how far in front of the brow it begins, the second row over the first.
const LOCKS: [(f32, f32, f32); 9] = [
    (-0.85, 0.8, 0.0),
    (-0.42, 1.0, 0.0),
    (0.0, 1.05, 0.0),
    (0.42, 1.0, 0.0),
    (0.85, 0.8, 0.0),
    (-0.62, 0.7, 0.3),
    (-0.2, 0.85, 0.3),
    (0.22, 0.8, 0.3),
    (0.64, 0.72, 0.3),
];

/// How many lumps across the brow.
const LUMPS: usize = 5;

/// The fringe, if the head has one.
pub(super) fn build(
    triangles: &mut Vec<Triangle>,
    layout: &Layout,
    shape: &HeadShape,
    axes: &HeadAxes,
) {
    let hang = layout.parts.fringe as f32;
    if hang <= 0.0 {
        return;
    }
    let skull = crown(shape);
    let (along, top, half) = (skull.along as f32, skull.back as f32, skull.half as f32);
    // From the crown forwards over the brow, each lump hanging down the face.
    let brow = along + hang * 0.6;
    for lump in 0..LUMPS {
        let across = (lump as f32 / (LUMPS - 1) as f32 - 0.5) * half * 1.5;
        // The middle ones hang furthest.
        let long = 1.0 - (across / (half * 1.2)).powi(2) * 0.4;
        let middle = axes.at(brow, top - hang * 0.35 * long, across);
        let size = Vec3::new(half * 0.32, hang * 0.5 * long, hang * 0.4);
        blob(triangles, middle, size);
    }
}

/// An animal's fringe, if it has one.
pub(super) fn over_brow(triangles: &mut Vec<Triangle>, layout: &Layout, shape: &HeadShape) {
    let hang = layout.parts.fringe as f32;
    if hang <= 0.0 {
        return;
    }
    let axes = HeadAxes::of(layout, shape);
    let half = crown(shape).half as f32;
    for (across, long, over) in LOCKS {
        let place = Vec3::new(across * half, over * hang * 0.15, 0.0);
        lock(triangles, &axes, shape, place, long * hang, half * 0.3);
    }
}

/// The end of a horse's mane, falling between its ears over its brow.
pub(super) fn forelock(triangles: &mut Vec<Triangle>, layout: &Layout, shape: &HeadShape) {
    let axes = HeadAxes::of(layout, shape);
    let long = layout.head.length as f32 * 0.2;
    let wide = crown(shape).half as f32 * 0.32;
    lock(triangles, &axes, shape, Vec3::ZERO, long, wide);
}

/// A lock of hair, three-sided, from this far across and up from the crown, forwards
/// over the brow and down the face to a point.
fn lock(
    triangles: &mut Vec<Triangle>,
    axes: &HeadAxes,
    shape: &HeadShape,
    place: Vec3,
    long: f32,
    wide: f32,
) {
    let skull = crown(shape);
    let (along, top) = (skull.along as f32, skull.back as f32);
    let row = |forward: f32, up: f32, wide: f32| {
        let on = |side: f32, out: f32| {
            axes.at(
                along + forward * long + out,
                top + up * long + out + place.y,
                place.x * (1.0 + forward * 0.15) + side * wide,
            )
        };
        [on(-1.0, 0.0), on(0.0, wide * 0.6), on(1.0, 0.0)]
    };
    let rows = [
        row(-0.25, 0.02, wide * 0.8),
        row(0.45, 0.12, wide),
        row(1.15, -0.35, wide * 0.8),
    ];
    let tip = axes.at(along + long * 1.6, top - long * 0.95, place.x * 1.25);
    for pair in rows.windows(2) {
        for side in 0..2 {
            let (a, b) = (pair[0][side], pair[0][side + 1]);
            let (c, d) = (pair[1][side], pair[1][side + 1]);
            triangles.extend([[a, d, b], [a, c, d]]);
        }
    }
    let [left, ridge, right] = rows[2];
    triangles.extend([[left, tip, ridge], [ridge, tip, right]]);
}
