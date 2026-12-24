//! A centipede: a flat, round head with venom claws closing under it, then a long row of
//! flat plates, one for each pair of legs and a narrower one between.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::plates::{Fine, Outline, on_curve, tube};
use super::super::{Kind, Made, Paint, Sizes, feelers, jaws};

/// How flat its plates are underneath and on top.
const FLAT: f32 = 0.6;
const HEAD: [[f32; 5]; 5] = [
    [-1.0, 0.62, 0.4, 0.5, 0.0],
    [-0.7, 0.92, 0.66, 0.66, 0.02],
    [0.0, 1.0, 0.72, 0.66, 0.02],
    [0.62, 0.78, 0.5, 0.5, -0.04],
    [0.98, 0.32, 0.18, 0.2, -0.12],
];

pub(super) fn build(layout: &Layout, sizes: &Sizes) -> Made {
    let mut made = Made::default();
    let pairs = layout
        .limbs()
        .filter(|limb| limb.role == shared::body::Role::JointedLeg)
        .count()
        / 2;
    let plates = (pairs * 2).max(4);
    let size = Vec3::new(sizes.across, sizes.deep, sizes.front);
    // Behind its base by an abdomen, if it is becoming something with one.
    let back = -sizes.rear.min(sizes.front) / sizes.front;
    let long = (1.0 - back) / plates as f32;
    for plate in 0..plates {
        let from = back + long * plate as f32;
        // Every other one narrower, and all of them narrower towards the tail.
        let small = if plate % 2 == 0 { 1.0 } else { 0.9 };
        let along = (from - back) / (1.0 - back);
        let wide = small * (0.74 + 0.26 * (along * 3.0).min(1.0));
        let row = |share: f32, half: f32, up: f32, raised: f32| {
            [
                from + long * share,
                half * wide,
                up * wide,
                up * wide * 0.92,
                raised,
            ]
        };
        let rows = [
            row(-0.08, 0.86, 0.7, 0.03),
            row(0.1, 1.0, 0.92, 0.03),
            row(0.5, 1.02, 1.0, 0.0),
            row(0.85, 0.9, 0.88, 0.0),
            row(1.02, 0.66, 0.6, 0.0),
        ];
        let outline = Outline::new(&rows, sizes.base, size).flat(FLAT);
        made.trunk.add_shaped(outline.whole(Fine(4, 12)));
    }
    let Some((middle, half)) = sizes.head else {
        return made;
    };
    let head = Outline::new(&HEAD, middle, half).flat(FLAT);
    made.paint(head.whole(Fine(6, 14)), Paint::Towards([196, 84, 30], 0.55));
    let on = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z) * half;
    let side = Vec3::new(0.8, 0.7, 0.3);
    jaws::beads(
        &mut made,
        &[
            (on(0.7, 0.46, 0.4), side, half.x * 0.12),
            (on(0.84, 0.32, 0.12), side, half.x * 0.1),
        ],
    );
    claws(&mut made, on(0.8, -0.35, -0.7), layout.parts.fangs as f32);
    feelers::build(&mut made, layout, Kind::Centipede, on(0.42, 0.25, 0.72));
    made
}

/// The pair of legs its bite is, stout and dark-tipped, curving in under its head.
fn claws(made: &mut Made, root: Vec3, long: f32) {
    if long <= 0.0 {
        return;
    }
    let long = long * 1.7;
    let at = |x: f32, y: f32, z: f32| root + Vec3::new(x, y, z) * long;
    let curve = [
        at(-0.1, 0.0, -0.1),
        at(0.26, -0.05, 0.22),
        at(0.16, -0.12, 0.72),
        at(-0.3, -0.12, 0.98),
    ];
    let ring = |share: f32, size: f32| (on_curve(&curve, share), long * size, long * size);
    let mut root = super::super::Shaped::default();
    root.add_both(tube(
        &[
            ring(0.0, 0.12),
            ring(0.25, 0.17),
            ring(0.5, 0.14),
            ring(0.72, 0.09),
        ],
        Vec3::Y,
        7,
    ));
    made.paint(root, Paint::Towards([214, 128, 44], 0.6));
    let mut tips = super::super::Shaped::default();
    tips.add_both(tube(
        &[ring(0.68, 0.085), ring(0.85, 0.055), ring(1.0, 0.005)],
        Vec3::Y,
        5,
    ));
    made.paint(tips, Paint::Shade(0.6));
}
