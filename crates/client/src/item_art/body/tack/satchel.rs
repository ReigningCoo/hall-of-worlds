//! A leather bag with a flap over its front and a strap to close it: a collar's pouch,
//! a saddlebag.

use bevy::prelude::*;

use super::shapes::{bar, lid, oblong, quad, wall};
use super::{Hold, Parts, Stuff};

/// Points round it.
const ROUND: usize = 12;
/// Down it, in shares of its height, and how full it is there.
const SIDES: [(f32, f32); 4] = [(0.0, 0.8), (0.25, 0.97), (0.75, 1.0), (1.0, 0.72)];
/// The flap from its back over its top and down its front: how far out, in shares of
/// its half thickness, and how far down, in shares of its height.
const FLAP: [(f32, f32); 5] = [
    (-0.8, -0.03),
    (0.55, -0.05),
    (1.0, 0.08),
    (1.14, 0.3),
    (1.14, 0.56),
];

/// A bag hanging from `top`, the middle of its top, its front facing `out`; `half` is
/// its half width, half height and half thickness.
pub(in crate::item_art) fn satchel(
    parts: &mut Parts,
    hold: Hold,
    top: Vec3,
    out: Vec3,
    half: Vec3,
) {
    let across = Vec3::Y.cross(out).normalize_or(Vec3::X);
    let at = |x: f32, down: f32, far: f32| {
        top + across * x * half.x - Vec3::Y * down * half.y * 2.0 + out * far * half.z
    };
    let rings = SIDES.map(|(down, full)| {
        oblong::<ROUND>(
            at(0.0, down, 0.0),
            across * half.x * full,
            out * half.z * full,
        )
    });
    let body = parts.of(Stuff::Leather, hold);
    for pair in rings.windows(2) {
        body.extend(wall([&pair[0], &pair[1]], true));
    }
    lid(body, &rings[0], Vec3::Y);
    lid(body, &rings[SIDES.len() - 1], Vec3::NEG_Y);

    let flap = parts.of(Stuff::Dark, hold);
    // Narrower at its lower edge.
    let edge = |(far, down): (f32, f32), side: f32| at(side * (1.03 - down * 0.25), down, far);
    let middle = at(0.0, 0.5, 0.0);
    for pair in FLAP.windows(2) {
        let face = [
            edge(pair[0], -1.0),
            edge(pair[0], 1.0),
            edge(pair[1], 1.0),
            edge(pair[1], -1.0),
        ];
        quad(flap, face, face.iter().sum::<Vec3>() / 4.0 - middle);
        // Its sides, back to the bag.
        for side in [-1.0, 1.0] {
            let back = |(far, down): (f32, f32)| edge((far * 0.6, down.max(0.05)), side);
            let [p, q] = [pair[0], pair[1]];
            let face = [edge(p, side), edge(q, side), back(q), back(p)];
            quad(flap, face, across * side);
        }
    }
    let end = FLAP[FLAP.len() - 1];
    let under = [
        edge(end, -1.0),
        edge(end, 1.0),
        edge((0.8, end.1), 1.0),
        edge((0.8, end.1), -1.0),
    ];
    quad(flap, under, Vec3::NEG_Y);

    let strap = parts.of(Stuff::Straw, hold);
    let wide = Vec2::new(half.x * 0.12, half.z * 0.1);
    let ends = [at(0.0, 0.38, 1.16), at(0.0, 0.68, 1.12)];
    bar(strap, ends, across, wide);
}
