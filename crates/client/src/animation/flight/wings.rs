//! A bird in the air: its folded wings opened bone by bone and beaten, the hands
//! after the arms, its body levelled, its legs trailing and its head still forwards.

use bevy::prelude::*;
use shared::body::{Role, Side};

use super::Pose;
use crate::common::Rig;
use crate::common::rig::{JointRole, RigJoint, WingBone};

/// How much of its lean a body loses in the air, and how far back its legs swing.
const LEVELLED: f32 = 0.75;
const TRAILING: f32 = 0.7;

/// How an open wing's joint lies: out from the body and forwards along it; how far up
/// it is held and beaten, in radians, and how far behind the shoulder's beat it is.
#[derive(Clone, Copy)]
pub(super) struct Spread {
    pub(super) out: f32,
    pub(super) forward: f32,
    pub(super) held: f32,
    pub(super) beaten: f32,
    pub(super) behind: f32,
}

const fn spread(bone: WingBone) -> Spread {
    let (out, forward, held, beaten, behind) = match bone {
        WingBone::Arm => (0.97, -0.12, 0.12, 0.5, 0.0),
        WingBone::Forearm => (0.95, 0.3, 0.06, 0.6, 0.35),
        WingBone::Hand => (0.93, -0.36, 0.0, 0.62, 0.9),
        WingBone::Inner => (0.08, -1.0, 0.09, 0.55, 0.2),
        // Fingers are `beside`'s.
        WingBone::Outer | WingBone::Finger(_) => (0.6, -0.8, 0.03, 0.62, 0.6),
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
    (rig.joints.iter()).any(|joint| matches!(joint.role, JointRole::Feathered(_)))
}

/// Opens the wings this far (0 folded to 1), at this turn of the beat.
pub(in crate::animation) fn open(pose: &mut Pose, rig: &Rig, up: f32, beat: f32) {
    let ease = up * up * (3.0 - 2.0 * up);
    let trunk = &rig.joints[0];
    let along = (trunk.to - trunk.from).normalize_or(Vec3::Z);
    let mut whole = vec![Quat::IDENTITY; rig.joints.len()];
    for (at, joint) in rig.joints.iter().enumerate() {
        let JointRole::Feathered(bone) = joint.role else {
            continue;
        };
        let mut spread = spread(bone);
        if bone == WingBone::Hand {
            spread.forward -= rig.swept;
        }
        let open = opened((trunk, along), joint, &spread, beat);
        whole[at] = Quat::IDENTITY.slerp(open, ease);
        let on = joint.parent.map_or(Quat::IDENTITY, |parent| whole[parent]);
        pose.turn(at, on.inverse() * whole[at]);
    }
    level(pose, rig, along, ease);
}

/// How far a joint turns from its fold to where it is at this beat.
pub(super) fn opened(
    (trunk, along): (&RigJoint, Vec3),
    joint: &RigJoint,
    spread: &Spread,
    beat: f32,
) -> Quat {
    let side = match joint.side {
        Some(Side::Left) => Side::Left.sign(),
        _ => Side::Right.sign(),
    } as f32;
    let way = (joint.to - joint.from).normalize_or(-along);
    // Out of the folded wing there: straight away from the spine.
    let middle = (joint.from + joint.to) / 2.0 - trunk.from;
    let folded = frame(way, middle - along * middle.dot(along));
    let above = Vec3::X.cross(along) * -1.0;
    let above = above * above.y.signum();
    let angle = spread.held + spread.beaten * (beat - spread.behind).sin();
    let (sin, cos) = angle.sin_cos();
    let outwards = Vec3::X * side * cos + above * sin;
    let up = above * cos - Vec3::X * side * sin;
    let open = frame(outwards * spread.out + along * spread.forward, up);
    open * folded.inverse()
}

/// The turn whose first way is this and whose second is nearest to `up`.
fn frame(way: Vec3, up: Vec3) -> Quat {
    let way = way.normalize_or(Vec3::Z);
    let up = (up - way * up.dot(way)).normalize_or(way.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(way, up, way.cross(up)))
}

/// Brings the body level, with its head and legs as they should be on it.
fn level(pose: &mut Pose, rig: &Rig, along: Vec3, ease: f32) {
    let lean = along.y.atan2(along.z);
    let down = lean * LEVELLED * ease;
    pose.turn_about(0, Vec3::X, down);
    for (at, joint) in rig.joints.iter().enumerate() {
        match joint.role {
            // Half at the neck's root and half at its top.
            JointRole::Neck | JointRole::Head => pose.turn_about(at, Vec3::X, -down * 0.5),
            JointRole::Limb(Role::Leg) if joint.bone == 0 => {
                pose.turn_about(at, Vec3::X, TRAILING * ease);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
