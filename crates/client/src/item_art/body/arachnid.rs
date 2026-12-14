//! An arachnid's jaws (Bestiary plan PR 11), on an insect's head
//! (`insect.rs`): a spider's fangs hanging down and curving in under the
//! front of its head, and a scorpion's pincers reaching forwards on jointed
//! arms from beside it, each ending in a swollen claw of two fingers.

use bevy::prelude::*;
use shared::body::{Layout, Side};

use super::insect::skull;
use super::{Triangle, blob, limb};

/// Fangs and pincers, if it has them, on its head.
pub(super) fn jaws(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let parts = layout.parts;
    if parts.fangs == 0 && parts.pincers == 0 {
        return;
    }
    let f = |value: i32| value as f32;
    let middle = skull(layout);
    let (across, up, deep) = (
        f(layout.head.half.0),
        f(layout.head.length) / 2.0,
        f(layout.head.half.1),
    );
    let at = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z);
    for side in Side::BOTH {
        let out = side.sign() as f32;
        if parts.fangs > 0 {
            // Thick at the root under the face, down and curving in to a point.
            let fang = f(parts.fangs);
            let base = at(out * across * 0.3, -up * 0.45, deep * 0.8);
            let thick = (fang * 0.2).max(6.0);
            limb(
                triangles,
                &[
                    (base, thick),
                    (
                        base + Vec3::new(out * fang * 0.08, -fang * 0.55, fang * 0.2),
                        thick * 0.7,
                    ),
                    (
                        base + Vec3::new(-out * fang * 0.08, -fang * 0.95, fang * 0.08),
                        2.0,
                    ),
                ],
            );
        }
        if parts.pincers > 0 {
            pincer(
                triangles,
                at(out * across * 0.85, -up * 0.3, deep * 0.3),
                out,
                f(parts.pincers),
            );
        }
    }
}

/// One pincer this long from `base`: out and forwards to the elbow, in and
/// forwards to the wrist, then the claw with its fixed and moving fingers.
fn pincer(triangles: &mut Vec<Triangle>, base: Vec3, out: f32, length: f32) {
    let thick = (length * 0.05).max(5.0);
    let elbow = base + Vec3::new(out * length * 0.32, length * 0.08, length * 0.18);
    let wrist = elbow + Vec3::new(-out * length * 0.1, -length * 0.04, length * 0.36);
    limb(
        triangles,
        &[(base, thick), (elbow, thick * 0.9), (wrist, thick * 1.1)],
    );
    let hand = wrist + Vec3::Z * length * 0.14;
    blob(
        triangles,
        hand,
        Vec3::new(length * 0.08, length * 0.06, length * 0.16),
    );
    let root = hand + Vec3::Z * length * 0.12;
    for (inward, finger) in [(0.0, 0.26), (1.0, 0.22)] {
        let side = out * (0.03 - inward * 0.07) * length;
        limb(
            triangles,
            &[
                (root + Vec3::X * side, thick * 0.8),
                (root + Vec3::new(side * 0.6, 0.0, length * finger), 2.0),
            ],
        );
    }
}
