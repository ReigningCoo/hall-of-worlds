//! A lion's mane: all round the neck and out past it on every side, framing the face
//! from behind the ears and under the jaw, and hanging down over the breast and back
//! over the shoulders.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{Feet, HeadShape, Layout};

use super::super::neck_curve::NeckCurve;
use super::super::{HeadAxes, Skin, Triangle, crown};

/// Points round it.
const ROUND: usize = 18;
/// How far out of the skin its longest hair stands, as a share of how long it hangs.
const OUT: f32 = 0.28;
/// How much further it stands out under the neck, over the breast.
const BREAST: f32 = 0.45;
/// Rings from over the shoulders to behind the ears: where along the neck, and how far
/// out, as a share of the longest.
const RINGS: [(f32, f32); 5] = [
    (-0.5, -0.06),
    (-0.3, 0.42),
    (0.0, 0.82),
    (0.4, 1.0),
    (0.75, 1.05),
];
/// Rings round the face: how far forwards of the ears as a share of the longest hair,
/// and how far out. The last is in the skin.
const FACE: [(f32, f32); 3] = [(0.0, 0.92), (0.3, 0.62), (0.22, -0.1)];
/// How much shorter every other lock is.
const RAGGED: f32 = 0.16;

/// Whether this mane goes all round a hunter's neck.
pub(super) fn is_one(layout: &Layout) -> bool {
    layout.parts.feet == Feet::Digitigrade && layout.parts.mane > layout.neck.radius * 2
}

pub(super) fn build(
    triangles: &mut Vec<Triangle>,
    layout: &Layout,
    shape: &HeadShape,
    skin: &Skin,
) {
    let long = layout.parts.mane as f32 * OUT;
    let most = layout.neck.radius as f32 * 5.0;
    let curve = NeckCurve::of(layout);
    let axes = HeadAxes::of(layout, shape);
    let skull = crown(shape);
    let middle = (skull.back - skull.belly) as f32 / 2.0;
    let face = axes.at(skull.along as f32 * 0.7, middle, 0.0);
    let ahead = (axes.at(1.0, 0.0, 0.0) - axes.at(0.0, 0.0, 0.0)).normalize();
    // Between the neck's way and the face's: behind the ears, and forward to the jaw.
    let neck = curve.along(0.5).normalize_or(Vec3::Z);
    let framing = (neck + ahead).normalize_or(Vec3::Z);
    let on_neck = RINGS.map(|(share, out)| {
        let near = share.max(0.0) * share.max(0.0);
        let turned = neck.lerp(framing, near).normalize_or(neck);
        (curve.at(share).lerp(face, near), turned, out)
    });
    let on_face = FACE.map(|(on, out)| (face + framing * on * long, framing, out));
    let rows: Vec<Vec<Vec3>> = (on_neck.into_iter().chain(on_face))
        .enumerate()
        .map(|(row, (from, along, out))| {
            let up = (Vec3::Y - along * Vec3::Y.dot(along)).normalize_or(Vec3::Y);
            (0..=ROUND)
                .map(|at| {
                    let (sin, cos) = (at as f32 / ROUND as f32 * TAU).sin_cos();
                    let way = up * cos + Vec3::X * sin;
                    let lock = 1.0 - RAGGED * ((at + row) % 2) as f32;
                    let low = 1.0 + BREAST * (-cos).max(0.0);
                    let out = if out > 0.0 { out * lock * low } else { out };
                    from + way * (skin.leaves(from, way, most) + out * long)
                })
                .collect()
        })
        .collect();
    for pair in rows.windows(2) {
        for at in 0..ROUND {
            let (a, b, c, d) = (pair[0][at], pair[0][at + 1], pair[1][at + 1], pair[1][at]);
            triangles.extend([[a, d, c], [a, c, b]]);
        }
    }
}
