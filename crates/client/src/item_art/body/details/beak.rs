//! A birdfolk's beak: a ridged upper half hooked over the end of a shorter lower one,
//! grown out of the front of the skull, with the gape between them running back into the
//! cheek and a slit of a nostril on either side.

use bevy::prelude::*;

use super::super::{Shaped, Triangle};
use super::face::Face;
use super::{DARK, on_both, outwards};

const UPPER: [u8; 3] = [214, 158, 62];
const LOWER: [u8; 3] = [184, 128, 50];
const TIP: [u8; 3] = [92, 70, 48];

/// Along the beak from inside the skull to its tip: how far, in its lengths, and how high
/// its ridge and its edge are and how wide its edge is, in the skull's end's half sizes.
type Step = [f32; 4];
const ABOVE: [Step; 6] = [
    [-0.22, 1.05, -0.1, 1.05],
    [0.0, 1.0, -0.14, 0.98],
    [0.3, 0.84, -0.2, 0.76],
    [0.6, 0.5, -0.3, 0.5],
    [0.86, -0.05, -0.58, 0.24],
    [1.0, -0.72, -0.86, 0.06],
];
const BELOW: [Step; 4] = [
    [-0.22, -1.0, -0.14, 0.94],
    [0.0, -0.98, -0.18, 0.88],
    [0.4, -0.8, -0.28, 0.6],
    [0.76, -0.52, -0.42, 0.2],
];

pub(super) fn build(details: &mut Shaped, face: &Face, long: f32) {
    let (end, across, tall) = face.snout();
    let half = Vec2::new(across.max(long * 0.3), tall.max(long * 0.3));
    let at = |[along, ..]: Step, x: f32, y: f32| {
        end + face.way(0.0, 0.0, 1.0) * along * long
            + face.way(0.0, 1.0, 0.0) * y * half.y
            + Vec3::X * x * half.x
    };
    // Its left side: the ridge, the round of the side and the edge.
    let line = |step: Step| {
        let [_, ridge, edge, wide] = step;
        [
            at(step, 0.0, ridge),
            at(step, wide * 0.52, ridge + (edge - ridge) * 0.22),
            at(step, wide * 0.94, ridge + (edge - ridge) * 0.66),
            at(step, wide, edge),
            at(step, 0.0, edge),
        ]
    };
    let mut half_of = |steps: &[Step], colours: [[u8; 3]; 2]| {
        let last = steps.len() - 2;
        for (step, pair) in steps.windows(2).enumerate() {
            let (from, to) = (line(pair[0]), line(pair[1]));
            let inside = (from[0] + from[4] + to[0] + to[4]) / 4.0;
            let mut side: Vec<Triangle> = Vec::new();
            for at in 0..4 {
                let (a, b, c, d) = (from[at], from[at + 1], to[at + 1], to[at]);
                let out = (a + b + c + d) / 4.0 - inside;
                side.extend([[a, b, c], [a, c, d]].map(|face| outwards(face, out)));
            }
            details.add_smooth(on_both(side));
            details.paint(colours[usize::from(step == last)]);
        }
    };
    half_of(&ABOVE, [UPPER, TIP]);
    half_of(&BELOW, [LOWER, LOWER]);
    // The nostril, a little off the side.
    let slit =
        |along: f32, up: f32| at([along, 0.0, 0.0, 0.0], 0.93 - along * 0.75, up) + Vec3::X * 2.0;
    let nostril = [slit(0.12, 0.42), slit(0.3, 0.36), slit(0.14, 0.24)];
    details.add_smooth(on_both(vec![outwards(nostril, Vec3::X)]));
    details.paint(DARK);
}
