//! A reptile's eye: a round ball in dark lids with a coloured iris and a slit of a
//! pupil, or a round one.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::super::details::{on_both, outwards};
use super::super::{Shaped, Triangle};

const PUPIL: [u8; 3] = [16, 13, 11];
const GLINT: [u8; 3] = [240, 240, 232];

/// A left eye on the skin.
pub(in crate::item_art::body) struct Eye {
    pub(in crate::item_art::body) at: Vec3,
    pub(in crate::item_art::body) out: Vec3,
    /// About the way the head points.
    pub(in crate::item_art::body) ahead: Vec3,
    pub(in crate::item_art::body) half: f32,
    pub(in crate::item_art::body) iris: [u8; 3],
    pub(in crate::item_art::body) lids: [u8; 3],
    pub(in crate::item_art::body) slit: bool,
}

/// It, and the same on the right.
pub(in crate::item_art::body) fn build(details: &mut Shaped, eye: &Eye) {
    let along = (eye.ahead - eye.out * eye.ahead.dot(eye.out)).normalize_or(Vec3::Z);
    let up = eye.out.cross(along);
    let up = up * up.y.signum();
    let on = |x: f32, y: f32, z: f32| eye.at + (along * x + up * y + eye.out * z) * eye.half;
    // A dome this big, its rim and its top this far out.
    let dome = |wide: f32, high: f32, rim: f32, top: f32| -> Vec<Triangle> {
        const POINTS: usize = 7;
        let ring = |at: usize| {
            let (sin, cos) = ((at % POINTS) as f32 / POINTS as f32 * TAU).sin_cos();
            on(cos * wide, sin * high, rim)
        };
        (0..POINTS)
            .map(|at| outwards([ring(at), ring(at + 1), on(0.0, 0.0, top)], eye.out))
            .collect()
    };
    let mut add = |part: Vec<Triangle>, colour| {
        details.add_smooth(on_both(part));
        details.paint(colour);
    };
    add(dome(1.4, 1.2, -0.1, 0.35), eye.lids);
    add(dome(1.0, 0.82, 0.12, 0.55), eye.iris);
    let (wide, high) = if eye.slit { (0.2, 0.72) } else { (0.5, 0.5) };
    let half = |side: f32| {
        [
            on(0.0, high, 0.3),
            on(side * wide, 0.0, 0.62),
            on(0.0, -high, 0.3),
        ]
    };
    match eye.slit {
        true => add(
            [1.0, -1.0]
                .map(|side| outwards(half(side), eye.out))
                .to_vec(),
            PUPIL,
        ),
        false => add(dome(wide, high, 0.42, 0.62), PUPIL),
    }
    let glint = [
        on(0.12, 0.26, 0.66),
        on(0.42, 0.26, 0.66),
        on(0.27, 0.52, 0.6),
    ];
    add(vec![outwards(glint, eye.out)], GLINT);
}
