//! What is at the front of a head: an ant's and a beetle's mandibles, a spider's fangs
//! under their stout roots, a scorpion's pincers on jointed arms, and eyes.

use bevy::prelude::*;

use super::super::reptiles::eye::{Eye, build as build_eye};
use super::super::{Shaped, details};
use super::legs::spike;
use super::plates::{on_curve, tube};
use super::{Made, Paint};

const TOOTH: Paint = Paint::Towards([96, 62, 40], 0.45);
const EYE: [u8; 3] = [14, 12, 14];

/// A pair of mandibles this long, from a place on the left: out and forwards, then
/// curving in to meet, toothed inside.
pub(super) fn mandibles(made: &mut Made, root: Vec3, long: f32, stout: f32) {
    let thick = (long * 0.13 * stout).max(6.0);
    let at = |x: f32, y: f32, z: f32| root + Vec3::new(x, y, z) * long;
    let curve = [
        root - Vec3::Z * thick,
        at(0.2, -0.02, 0.28),
        at(0.2, -0.05, 0.62),
        at(-0.1, -0.08, 0.95),
    ];
    let ring = |share: f32, size: f32| (on_curve(&curve, share), thick * size, thick * size * 0.7);
    let jaw = tube(
        &[
            ring(0.0, 1.1),
            ring(0.25, 1.3),
            ring(0.5, 1.15),
            ring(0.72, 0.8),
            ring(0.9, 0.42),
            ring(1.0, 0.08),
        ],
        Vec3::Y,
        6,
    );
    let mut both = Shaped::default();
    both.add_both(jaw);
    let mut teeth = Vec::new();
    for share in [0.5, 0.64, 0.78] {
        let on = on_curve(&curve, share);
        let size = thick * (1.35 - share);
        spike(
            &mut teeth,
            on,
            on + Vec3::new(-1.7, 0.0, 0.5) * size,
            size * 0.4,
        );
    }
    both.add_hard(details::on_both(teeth));
    made.paint(both, TOOTH);
}

/// A pair of fangs hanging from stout roots under the front of a face, curving in to
/// points; the roots thick at the top (`root`) and this wide.
pub(super) fn fangs(made: &mut Made, root: Vec3, long: f32, wide: f32) {
    let at = |x: f32, y: f32, z: f32| root + Vec3::new(x, y, z) * long;
    made.limbs.add_both(tube(
        &[
            (at(0.0, 0.16, -0.3), wide * 0.6, wide * 0.6),
            (at(0.0, 0.1, -0.02), wide * 0.95, wide),
            (at(0.0, -0.18, 0.2), wide, wide * 1.05),
            (at(0.0, -0.5, 0.2), wide * 0.72, wide * 0.8),
            (at(0.0, -0.58, 0.17), wide * 0.3, wide * 0.3),
        ],
        Vec3::Z,
        8,
    ));
    let fang = tube(
        &[
            (at(0.05, -0.46, 0.24), wide * 0.32, wide * 0.32),
            (at(0.04, -0.72, 0.28), wide * 0.26, wide * 0.26),
            (at(-0.02, -0.95, 0.18), wide * 0.14, wide * 0.14),
            (at(-0.06, -1.05, 0.05), wide * 0.02, wide * 0.02),
        ],
        Vec3::Z,
        5,
    );
    let mut both = Shaped::default();
    both.add_both(fang);
    made.paint(both, Paint::Towards([128, 40, 26], 0.7));
}

/// A pair of eyes: a bead at each place on the left, this big, out this way.
pub(super) fn beads(made: &mut Made, beads: &[(Vec3, Vec3, f32)]) {
    let mut eyes = Shaped::default();
    for (at, out, half) in beads {
        let mut eye = Shaped::default();
        build_eye(
            &mut eye,
            &Eye {
                at: *at,
                out: out.normalize_or(Vec3::X),
                ahead: Vec3::Z,
                half: *half * 0.75,
                iris: EYE,
                lids: EYE,
                slit: false,
            },
        );
        // A bead has no pupil: all but its glint is one colour.
        let glint = eye.triangles.len() - 2;
        let shine = Shaped {
            triangles: eye.triangles.split_off(glint),
            normals: eye.normals.split_off(glint),
            ..default()
        };
        eye.colours.clear();
        eyes.add_shaped(eye);
        made.paint(shine, Paint::Plain([214, 216, 220]));
    }
    made.paint(eyes, Paint::Plain(EYE));
}

/// A scorpion's pincers, this long, from their roots on the left: a short upper arm out,
/// a forearm forwards, then a swollen hand with one finger fixed and one that closes.
pub(super) fn pincers(made: &mut Made, root: Vec3, long: f32) {
    let thick = long * 0.052;
    let at = |x: f32, y: f32, z: f32| root + Vec3::new(x, y, z) * long;
    let (elbow, wrist) = (at(0.3, 0.1, 0.16), at(0.2, 0.05, 0.46));
    let segment = |from: Vec3, to: Vec3, [a, b, c]: [f32; 3]| {
        let on = |share: f32, size: f32| (from.lerp(to, share), thick * size, thick * size * 1.1);
        tube(
            &[
                on(-0.04, a * 0.7),
                on(0.12, a),
                on(0.55, b),
                on(0.9, c),
                on(1.03, c * 0.6),
            ],
            Vec3::Y,
            7,
        )
    };
    let mut arm = segment(at(-0.08, 0.0, -0.05), at(0.05, 0.02, 0.05), [0.9, 1.0, 0.9]);
    arm.add_shaped(segment(at(0.04, 0.02, 0.04), elbow, [0.8, 1.15, 1.2]));
    arm.add_shaped(segment(elbow, wrist, [1.0, 1.45, 1.05]));
    // The hand turned in a little, fat at its root.
    let hand = [wrist, wrist + Vec3::new(-0.045, -0.01, 0.2) * long];
    let on =
        |share: f32, wide: f32, high: f32| (hand[0].lerp(hand[1], share), long * wide, long * high);
    arm.add_shaped(tube(
        &[
            on(-0.06, 0.03, 0.03),
            on(0.12, 0.072, 0.066),
            on(0.45, 0.092, 0.08),
            on(0.8, 0.078, 0.064),
            on(1.02, 0.045, 0.04),
        ],
        Vec3::Y,
        9,
    ));
    made.limbs.add_both(arm);
    let mut fingers = Shaped::default();
    // The fixed one outside, the one that closes inside, bowed apart and meeting.
    for (side, bow, reach) in [(0.045, 0.035, 0.3), (-0.05, -0.045, 0.27)] {
        let base = hand[0].lerp(hand[1], 0.86) + Vec3::X * side * long;
        let on = |x: f32, z: f32| base + Vec3::new(x - 0.02 * z / 0.3, 0.0, z) * long;
        let curve = [
            on(0.0, 0.0),
            on(bow, reach * 0.4),
            on(bow * 0.7, reach * 0.75),
            on(-side * 0.8, reach),
        ];
        let ring =
            |share: f32, size: f32| (on_curve(&curve, share), thick * size, thick * size * 1.15);
        fingers.add_shaped(tube(
            &[
                ring(0.0, 0.8),
                ring(0.3, 0.72),
                ring(0.7, 0.48),
                ring(1.0, 0.06),
            ],
            Vec3::Y,
            6,
        ));
    }
    let mut both = Shaped::default();
    both.add_both(fingers);
    made.paint(both, Paint::Towards([92, 44, 30], 0.4));
}
