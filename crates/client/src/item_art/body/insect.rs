//! An insect's head (mob combat abilities plan PR 12): a giant ant's head sits in
//! front of its body rather than on a neck, with mandibles closing in front of it
//! and elbowed antennae up and forwards from its brow. A beetle's horn
//! (`Horns::Beetle`) rises from the front of its head, curving up and forwards.

use bevy::prelude::*;
use shared::body::{Horns, Layout, Role, Side};

use super::trunk::Axes;
use super::{Triangle, limb, point};

/// Whether this is an insect's body: jointed legs and no person on top.
pub(super) fn is_insect(layout: &Layout) -> bool {
    layout.upper.is_none() && layout.limbs().any(|limb| limb.role == Role::JointedLeg)
}

/// The middle of an insect's head: out in front of its body, a little raised.
pub(super) fn skull(layout: &Layout) -> Vec3 {
    let axes = Axes::of(layout);
    let head = layout.head;
    point(layout.chin())
        + axes.along * head.half.1 as f32 * 0.85
        + Vec3::Y * head.length as f32 * 0.1
}

/// Mandibles and antennae, if it has them, on its head.
pub(super) fn feelers(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let f = |value: i32| value as f32;
    let parts = layout.parts;
    let middle = skull(layout);
    let (across, up, deep) = (
        f(layout.head.half.0),
        f(layout.head.length) / 2.0,
        f(layout.head.half.1),
    );
    let at = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z);
    for side in Side::BOTH {
        let out = side.sign() as f32;
        if parts.mandibles > 0 {
            // Out and forwards from the jaw, then curving in to meet.
            let jaw = f(parts.mandibles);
            let base = at(out * across * 0.45, -up * 0.4, deep * 0.75);
            let thick = (jaw * 0.14).max(6.0);
            limb(
                triangles,
                &[
                    (base, thick),
                    (
                        base + Vec3::new(out * jaw * 0.3, -jaw * 0.05, jaw * 0.55),
                        thick * 0.75,
                    ),
                    (
                        base + Vec3::new(out * jaw * 0.05, -jaw * 0.08, jaw * 0.95),
                        2.0,
                    ),
                ],
            );
        }
        if parts.antennae > 0 {
            // The long first segment up and out, then the elbow and forwards.
            let reach = f(parts.antennae);
            let base = at(out * across * 0.3, up * 0.45, deep * 0.6);
            let elbow = base + Vec3::new(out * reach * 0.25, reach * 0.35, reach * 0.05);
            let thick = (reach * 0.025).max(3.0);
            limb(
                triangles,
                &[
                    (base, thick),
                    (elbow, thick),
                    (
                        elbow + Vec3::new(out * reach * 0.2, reach * 0.05, reach * 0.5),
                        thick * 0.7,
                    ),
                ],
            );
        }
    }
}

/// A rhinoceros beetle's horn, if it has one: from low on the front of its
/// head, forwards and sweeping up to a point.
pub(super) fn horn(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let parts = layout.parts;
    if parts.horns != Horns::Beetle || parts.horn_length <= 0 {
        return;
    }
    let horn = parts.horn_length as f32;
    let (up, deep) = (layout.head.length as f32 / 2.0, layout.head.half.1 as f32);
    let base = skull(layout) + Vec3::new(0.0, up * 0.1, deep * 0.8);
    let thick = (horn * 0.13).max(8.0);
    limb(
        triangles,
        &[
            (base, thick),
            (base + Vec3::new(0.0, horn * 0.2, horn * 0.5), thick * 0.7),
            (base + Vec3::new(0.0, horn * 0.75, horn * 0.7), 2.0),
        ],
    );
}
