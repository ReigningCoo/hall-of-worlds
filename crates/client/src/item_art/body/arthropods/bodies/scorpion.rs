//! A scorpion: one shield over its front with its eyes on top, seven plates across its
//! back narrowing to its tail (`tail.rs`), and its pincers.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::plates::{Fine, Outline, tube};
use super::super::{Made, Sizes, jaws};

/// Its front shield, along its front body.
const SHIELD: [[f32; 5]; 5] = [
    [0.2, 0.72, 0.6, 0.6, 0.0],
    [0.28, 1.04, 0.98, 0.9, 0.0],
    [0.62, 1.0, 0.96, 0.9, 0.0],
    [0.95, 0.76, 0.76, 0.74, 0.0],
    [1.03, 0.6, 0.5, 0.56, -0.05],
];
/// Under a person's body it is as full as what it carries stands on.
const TAURS: [[f32; 5]; 5] = [
    [0.2, 0.72, 0.6, 0.6, 0.0],
    [0.28, 1.04, 1.02, 0.98, 0.0],
    [0.7, 1.02, 1.02, 0.98, 0.0],
    [0.98, 0.8, 0.94, 0.9, 0.0],
    [1.12, 0.5, 0.5, 0.5, 0.0],
];
/// Its back, in shares of its abdomen's length.
const BACK: [[f32; 5]; 6] = [
    [-1.02, 0.3, 0.34, 0.34, 0.08],
    [-0.86, 0.6, 0.66, 0.58, 0.04],
    [-0.5, 1.04, 0.98, 0.84, 0.0],
    [-0.2, 1.14, 1.04, 0.92, 0.0],
    [0.08, 1.08, 1.02, 0.92, 0.0],
    [0.25, 0.92, 0.88, 0.84, 0.0],
];
const PLATES: usize = 7;
/// Its face, in its head's half sizes.
const FACE: [[f32; 5]; 5] = [
    [-1.4, 0.8, 0.72, 0.66, 0.0],
    [-0.5, 0.94, 0.8, 0.7, 0.0],
    [0.2, 0.8, 0.62, 0.6, -0.04],
    [0.55, 0.62, 0.42, 0.44, -0.08],
    [0.66, 0.4, 0.22, 0.24, -0.1],
];

pub(super) fn build(layout: &Layout, sizes: &Sizes) -> Made {
    let mut made = Made::default();
    let body = Vec3::new(sizes.across, sizes.deep, sizes.front);
    let taur = layout.upper.is_some();
    let shield = if taur { &TAURS } else { &SHIELD };
    let shield = Outline::new(shield, sizes.base, body).flat(0.4);
    made.trunk.add_shaped(shield.whole(Fine(8, 16)));
    // Its plates go on in under its shield.
    let rear = if sizes.rear > 0.0 {
        sizes.rear
    } else {
        sizes.front * 0.4
    };
    let back = Outline::new(&BACK, sizes.base, Vec3::new(sizes.across, sizes.deep, rear)).flat(0.4);
    let [from, to] = back.ends();
    let cuts: Vec<f32> = (0..=PLATES)
        .map(|at| from + (to - from) * (at as f32 / PLATES as f32).powf(0.92))
        .collect();
    made.trunk.add_shaped(back.plates(&cuts, Fine(3, 14)));
    made.bands(&back, &cuts);
    let Some((middle, half)) = sizes.head else {
        return made;
    };
    made.trunk.add_shaped(
        Outline::new(&FACE, middle, half)
            .flat(0.4)
            .whole(Fine(6, 14)),
    );
    let on = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z) * half;
    let (up, side) = (Vec3::new(0.5, 1.0, 0.1), Vec3::new(0.9, 0.5, 0.6));
    jaws::beads(
        &mut made,
        &[
            (on(0.16, 0.8, -0.35), up, half.x * 0.12),
            (on(0.64, 0.38, 0.32), side, half.x * 0.075),
            (on(0.72, 0.36, 0.14), side, half.x * 0.07),
        ],
    );
    // Its small jaws, side by side in front of its mouth.
    let jaw = |z: f32, size: f32| (on(0.24, -0.12, z), half.x * size, half.x * size * 1.1);
    made.limbs.add_both(tube(
        &[
            jaw(0.4, 0.17),
            jaw(0.72, 0.22),
            jaw(1.0, 0.16),
            jaw(1.16, 0.03),
        ],
        Vec3::Y,
        6,
    ));
    let pincers = layout.parts.pincers as f32;
    if pincers > 0.0 {
        jaws::pincers(&mut made, on(0.7, -0.25, 0.3), pincers);
    }
    made
}
