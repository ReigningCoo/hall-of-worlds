//! Wings beside four legs, or that are the forelegs, in the air (`item_art::body::wings`):
//! a pair or two opened bone by bone, the skin stretched between the spread fingers, beaten slowly with spells of
//! gliding between; and the legs drawn up behind.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{Role, Side};

use super::Pose;
use super::wings::{Spread, opened};
use crate::common::Rig;
use crate::common::rig::{JointRole, WingBone};

/// How long a spell of beating and the glide after it are together, in seconds.
const SPELL: f32 = 7.0;
/// How much of a beat is left in a glide.
const GLIDE: f32 = 0.12;
/// How far a second pair is behind the first, in radians of the beat.
const BEHIND: f32 = 2.2;

/// How far a leg is drawn back from its shoulder or hip, its lower bone after it and its
/// foot, in radians.
const FORE: [f32; 3] = [0.75, 0.75, 0.7];
const HIND: [f32; 3] = [1.0, 1.0, 0.6];

const fn spread(bone: WingBone) -> Spread {
    let (out, forward, held, beaten, behind) = match bone {
        WingBone::Arm => (0.95, 0.06, 0.22, 0.42, 0.0),
        WingBone::Forearm => (0.92, 0.38, 0.1, 0.46, 0.3),
        WingBone::Finger(0) => (0.96, -0.26, -0.02, 0.56, 0.75),
        WingBone::Finger(1) => (0.78, -0.62, 0.0, 0.54, 0.85),
        WingBone::Finger(2) => (0.48, -0.88, 0.03, 0.5, 0.85),
        WingBone::Finger(_) => (0.15, -0.99, 0.06, 0.46, 0.7),
        _ => (0.03, -1.0, 0.12, 0.42, 0.3),
    };
    Spread {
        out,
        forward,
        held,
        beaten,
        behind,
    }
}

pub(super) fn has_any(rig: &Rig) -> bool {
    let fingered = JointRole::Feathered(WingBone::Finger(0));
    rig.joints.iter().any(|joint| joint.role == fingered)
}

/// How strongly it beats at this time: always near the ground and as it climbs, now and
/// then `up` high (0 low to 1).
pub(super) fn strength(now: f32, seed: f32, up: f32) -> f32 {
    let spell = (now * TAU / SPELL + seed).sin() * 1.6 + 0.5;
    let beating = GLIDE + (1.0 - GLIDE) * smooth(spell);
    1.0 + (beating - 1.0) * smooth(up)
}

pub(super) fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Opens the wings this far (0 folded to 1), at this turn of the beat, this strongly.
pub(super) fn open(pose: &mut Pose, rig: &Rig, ease: f32, (beat, strength): (f32, f32)) {
    let trunk = &rig.joints[0];
    let along = (trunk.to - trunk.from).normalize_or(Vec3::Z);
    // How far each has turned from its rest: as it is on the ground, and as it is now.
    let mut landed = vec![Quat::IDENTITY; rig.joints.len()];
    let mut whole = landed.clone();
    for (at, joint) in rig.joints.iter().enumerate() {
        let Some(bone) = rig.wing_bone(at) else {
            continue;
        };
        let mut spread = spread(bone);
        spread.beaten *= strength;
        let beat = beat - BEHIND * joint.nth as f32;
        let open = opened((trunk, along), joint, &spread, beat);
        let on = |turned: &[Quat]| joint.parent.map_or(Quat::IDENTITY, |parent| turned[parent]);
        landed[at] = on(&landed) * pose.turns[at];
        whole[at] = landed[at].slerp(open, ease);
        pose.turns[at] = (on(&whole).inverse() * whole[at]).normalize();
    }
}

/// Draws the legs up and back this far (0 as they walk to 1), but not those that are wings.
pub(super) fn tuck(pose: &mut Pose, rig: &Rig, ease: f32) {
    for (at, joint) in rig.joints.iter().enumerate() {
        let back = match joint.role {
            JointRole::Limb(Role::Foreleg) if !rig.wings_walked => FORE,
            JointRole::Limb(Role::Hindleg) => HIND,
            _ => continue,
        };
        let side = joint.side.map_or(1, Side::sign) as f32;
        let angle = back.get(joint.bone).copied().unwrap_or(0.0);
        let drawn = match joint.bone {
            // Out to the side: round to lie along the body.
            0 => Quat::from_rotation_y(angle * side),
            _ => Quat::from_rotation_x(angle),
        };
        pose.turns[at] = pose.turns[at].slerp(drawn, ease);
    }
}

#[cfg(test)]
mod tests;
