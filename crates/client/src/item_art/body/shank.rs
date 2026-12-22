//! An animal's leg below its skin (`skin.rs`): from inside the end of the gaskin or
//! forearm over the hock or knee, down the shank to the last joint above the ground,
//! then a hoof widening to the ground or a paw on it.

use bevy::prelude::*;
use shared::body::{Feet, Layout, Limb, Role};

use super::{Triangle, blob, limb, point};

/// How far down the bone above it a shank comes out of the skin.
pub(super) const SHANK_FROM: f32 = 0.72;
/// How far down that bone it begins, well inside the skin: a core for where a slender
/// leg is hardly thicker than the skin's cubes.
const CORE_FROM: f32 = 0.35;

/// Whether a limb is an animal's leg: its upper part in the skin, the rest a shank.
pub(super) fn has_shank(leg: &Limb) -> bool {
    matches!(leg.role, Role::Foreleg | Role::Hindleg) && leg.bones.iter().flatten().count() >= 3
}

/// The shank and a paw, smooth, and a hoof, hard-edged.
pub(super) fn build(
    smooth: &mut Vec<Triangle>,
    hard: &mut Vec<Triangle>,
    layout: &Layout,
    leg: &Limb,
) {
    let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
    let bones: Vec<_> = leg.bones.iter().flatten().collect();
    let thick = |bone: usize| bones[bone].end_radius as f32;
    let last = bones.len() - 1;
    // Inside the skin where it begins, so no end of it shows.
    let mut path = [CORE_FROM, SHANK_FROM]
        .map(|share| (joints[1].lerp(joints[2], share), thick(1) * 0.72))
        .to_vec();
    path.extend((1..last).map(|bone| (joints[bone + 1], thick(bone))));
    limb(smooth, &path);
    let (ankle, radius) = path[path.len() - 1];
    let ground = joints[last + 1];
    let foot = leg.foot as f32;
    if leg.foot == 0 {
        limb(smooth, &[(ankle, radius), (ground, radius * 0.3)]);
    } else if layout.parts.feet == Feet::Hooves {
        let toe = ground + Vec3::Z * foot * 0.3;
        limb(hard, &[(ankle, radius), (toe, radius * 1.4)]);
    } else {
        limb(smooth, &[(ankle, radius), (ground, radius * 0.9)]);
        blob(
            smooth,
            ground + Vec3::new(0.0, radius, foot * 0.25),
            Vec3::new(radius * 1.3, radius, foot * 0.5),
        );
    }
}

/// The corners it begins with, for tests that they are inside the skin.
#[cfg(test)]
pub(super) fn first_ring(layout: &Layout, leg: &Limb) -> Vec<Vec3> {
    let (mut smooth, mut hard) = (Vec::new(), Vec::new());
    build(&mut smooth, &mut hard, layout, leg);
    let joints: Vec<Vec3> = layout.joints(leg).into_iter().map(point).collect();
    let start = joints[1].lerp(joints[2], CORE_FROM);
    let near = leg.bones[1].map_or(0.0, |bone| bone.end_radius as f32 * 0.75);
    (smooth.into_iter().flatten())
        .filter(|corner| corner.distance(start) < near)
        .collect()
}
