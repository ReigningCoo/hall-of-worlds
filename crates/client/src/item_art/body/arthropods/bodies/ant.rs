//! An ant: a broad, heart-shaped head on a thin neck, a humped middle, a waist no thicker
//! than a leg with a knot in it, and a gaster of plates overlapping to a point.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::plates::{Fine, Outline};
use super::super::{Kind, Made, Sizes, feelers, jaws};

/// Its middle, from its waist to its neck: along it, half width, up, down, raised.
const MIDDLE: [[f32; 5]; 7] = [
    [0.13, 0.12, 0.14, 0.14, -0.05],
    [0.18, 0.42, 0.46, 0.46, 0.0],
    [0.36, 0.6, 0.72, 0.62, 0.05],
    [0.52, 0.58, 0.62, 0.66, 0.1],
    [0.72, 0.8, 0.82, 0.7, 0.16],
    [0.9, 0.62, 0.62, 0.55, 0.1],
    [0.99, 0.18, 0.18, 0.18, 0.06],
];
const NECK: [[f32; 5]; 3] = [
    [0.93, 0.24, 0.22, 0.22, 0.06],
    [1.02, 0.2, 0.18, 0.18, 0.05],
    [1.2, 0.24, 0.24, 0.24, 0.04],
];
/// Its waist, with a knot standing up in the middle.
const WAIST: [[f32; 5]; 5] = [
    [-0.16, 0.16, 0.16, 0.16, 0.0],
    [-0.08, 0.17, 0.2, 0.16, -0.04],
    [0.0, 0.26, 0.62, 0.18, -0.06],
    [0.08, 0.17, 0.22, 0.16, -0.06],
    [0.2, 0.2, 0.2, 0.2, -0.04],
];
/// Its gaster, in shares of the abdomen's length.
const GASTER: [[f32; 5]; 7] = [
    [-1.02, 0.03, 0.03, 0.03, -0.2],
    [-0.93, 0.34, 0.34, 0.34, -0.12],
    [-0.74, 0.86, 0.86, 0.78, 0.04],
    [-0.5, 1.12, 1.14, 0.96, 0.16],
    [-0.3, 0.98, 1.02, 0.84, 0.16],
    [-0.17, 0.52, 0.55, 0.46, 0.08],
    [-0.12, 0.06, 0.06, 0.06, 0.02],
];
const PLATES: [f32; 6] = [-1.02, -0.84, -0.68, -0.5, -0.32, -0.12];
/// Its head, in its own half sizes from its middle: hollowed behind, wide at its cheeks.
const HEAD: [[f32; 5]; 6] = [
    [-0.96, 0.3, 0.42, 0.42, 0.0],
    [-0.84, 0.72, 0.72, 0.68, 0.02],
    [-0.4, 0.98, 0.98, 0.9, 0.04],
    [0.15, 0.96, 0.92, 0.84, 0.0],
    [0.68, 0.68, 0.58, 0.58, -0.08],
    [0.94, 0.34, 0.26, 0.28, -0.14],
];

pub(super) fn build(layout: &Layout, sizes: &Sizes) -> Made {
    let mut made = Made::default();
    let body = Vec3::new(sizes.across, sizes.deep, sizes.front);
    let part = |rows: &[[f32; 5]]| Outline::new(rows, sizes.base, body);
    made.trunk.add_shaped(part(&MIDDLE).whole(Fine(9, 12)));
    made.trunk.add_shaped(part(&WAIST).whole(Fine(6, 8)));
    if sizes.rear > 0.0 {
        let stout = stout(sizes);
        // Its front stays at the waist's end, however long it is.
        let waist = Vec3::Z * (sizes.rear * 0.12 - sizes.front * 0.155);
        let gaster = Outline::new(
            &GASTER,
            sizes.base + waist,
            Vec3::new(sizes.across * stout, sizes.deep * stout, sizes.rear),
        );
        made.trunk.add_shaped(gaster.plates(&PLATES, Fine(4, 14)));
        made.bands(&gaster, &PLATES);
    }
    let Some((middle, half)) = sizes.head else {
        return made;
    };
    made.trunk.add_shaped(part(&NECK).whole(Fine(2, 7)));
    let head = Outline::new(&HEAD, middle, half);
    made.trunk.add_shaped(head.whole(Fine(8, 14)));
    let on = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z) * half;
    let side = Vec3::new(1.0, 0.45, 0.35);
    jaws::beads(&mut made, &[(on(0.9, 0.36, 0.12), side, half.x * 0.17)]);
    let jaw = layout.parts.mandibles as f32;
    if jaw > 0.0 {
        jaws::mandibles(&mut made, on(0.4, -0.25, 0.78), jaw, 1.15);
    }
    feelers::build(&mut made, layout, Kind::Ant, on(0.3, 0.48, 0.62));
    made
}

/// How much stouter its gaster is than usual: a queen's is longer, not much stouter.
pub(super) fn stout(sizes: &Sizes) -> f32 {
    (sizes.rear / (sizes.front * 1.3))
        .clamp(0.6, 2.2)
        .powf(0.45)
}
