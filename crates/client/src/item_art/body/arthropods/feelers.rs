//! Feelers: an ant's bent at an elbow, a beetle's short and ending in a club, a
//! centipede's long and sweeping, each thinning towards its tip.

use bevy::prelude::*;
use shared::body::Layout;

use super::plates::{on_curve, tube};
use super::{Kind, Made};

/// How many corners round a feeler, and how many rings along it.
const CORNERS: usize = 5;
const RINGS: usize = 7;

/// A pair, from this place on the left of the head.
pub(super) fn build(made: &mut Made, layout: &Layout, kind: Kind, root: Vec3) {
    let long = layout.parts.antennae as f32;
    if long <= 0.0 {
        return;
    }
    let thick = (long * 0.028).max(4.0);
    let at = |x: f32, y: f32, z: f32| root + Vec3::new(x, y, z) * long;
    let path: Vec<(Vec3, f32, f32)> = match kind {
        // Straight out to the elbow, then forwards, thicker at the tip.
        Kind::Ant => vec![
            (root, thick * 0.9, thick * 0.9),
            (at(0.13, 0.2, 0.03), thick * 0.8, thick * 0.8),
            (at(0.25, 0.36, 0.06), thick * 0.9, thick * 0.9),
            (at(0.285, 0.375, 0.12), thick * 0.75, thick * 0.75),
            (at(0.36, 0.37, 0.33), thick * 0.9, thick * 0.9),
            (at(0.42, 0.33, 0.52), thick * 1.15, thick * 1.15),
            (at(0.44, 0.29, 0.62), thick * 0.5, thick * 0.5),
        ],
        Kind::Beetle => {
            let thick = thick * 1.35;
            vec![
                (root, thick * 0.8, thick * 0.8),
                (at(0.4, 0.12, 0.1), thick * 0.65, thick * 0.65),
                (at(0.72, 0.1, 0.32), thick * 0.6, thick * 0.6),
                (at(0.8, 0.08, 0.44), thick * 1.5, thick * 1.1),
                (at(0.88, 0.05, 0.6), thick * 1.6, thick * 1.1),
                (at(0.92, 0.03, 0.68), thick * 0.6, thick * 0.5),
            ]
        }
        _ => {
            let curve = [
                root,
                at(0.18, 0.13, 0.22),
                at(0.42, 0.18, 0.5),
                at(0.72, 0.08, 0.72),
            ];
            (0..=RINGS)
                .map(|ring| {
                    let share = ring as f32 / RINGS as f32;
                    let size = thick * (1.35 - share);
                    (on_curve(&curve, share), size, size)
                })
                .collect()
        }
    };
    made.limbs.add_both(tube(&path, Vec3::Y, CORNERS));
}
