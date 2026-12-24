//! An insect, a spider, a scorpion or a centipede dying: it rolls over onto its back and
//! its legs draw in over its belly, a sting's tail falling out straight behind it. Its
//! joints' turns are from its rest pose, each bone's in the space of the one before.

use std::f32::consts::PI;

use bevy::prelude::*;
use shared::body::{Role, Side};

use crate::animation::pose::Pose;
use crate::common::Rig;
use crate::common::rig::{JointRole, RigJoint};

/// Which way a left leg's bones point once drawn in, as the body stands: out and a
/// little down, in across it, then back up to it; and how far they spread along it.
const DRAWN_IN: [Vec3; 3] = [
    Vec3::new(0.94, -0.2, 0.0),
    Vec3::new(-0.6, -0.8, 0.0),
    Vec3::new(-0.75, 0.5, 0.0),
];
const SPREAD: f32 = 0.45;
/// Which way a sting's tail lies, along it.
const TAIL: [Vec3; 3] = [
    Vec3::new(0.0, 0.05, -1.0),
    Vec3::new(0.12, -0.1, -1.0),
    Vec3::new(0.3, -0.35, -0.8),
];

/// The pose this far through its fall (0 standing, 1 lying), `back` how high its back is
/// above the joint it all hangs from.
pub(super) fn belly_up(pose: &mut Pose, rig: &Rig, back: f32, fallen: f32) {
    let gone = |from: f32, to: f32| {
        let share = ((fallen - from) / (to - from)).clamp(0.0, 1.0);
        share * share * (3.0 - 2.0 * share)
    };
    let (over, drawn) = (gone(0.0, 0.8), gone(0.2, 1.0));
    pose.turn(0, Quat::from_rotation_z(PI * over));
    // Its back on the ground at the end.
    pose.lift.y = (back - rig.joints[0].from.y) * over;
    // Each joint's own turn is what is left of its bone's after the one before's.
    let mut whole = vec![Quat::IDENTITY; rig.joints.len()];
    for (at, joint) in rig.joints.iter().enumerate() {
        let before = joint.parent.map_or(Quat::IDENTITY, |parent| whole[parent]);
        whole[at] = match target(rig, joint) {
            Some(way) => {
                let rest = (joint.to - joint.from).normalize_or(way);
                Quat::IDENTITY.slerp(Quat::from_rotation_arc(rest, way), drawn)
            }
            None => before,
        };
        if joint.parent.is_some() {
            pose.turn(at, before.inverse() * whole[at]);
        }
    }
}

/// Which way a bone points in the end, for a leg's or a tail's.
fn target(rig: &Rig, joint: &RigJoint) -> Option<Vec3> {
    let way = match joint.role {
        JointRole::Limb(Role::JointedLeg) => {
            // As far forwards or back as its leg was, a little of it.
            let hip = rig.joints.iter().find(|hip| {
                hip.role == joint.role && hip.side == joint.side && hip.nth == joint.nth
            })?;
            let ahead = (hip.to - hip.from).normalize_or(Vec3::X).z;
            let way = *DRAWN_IN.get(joint.bone)? + Vec3::Z * ahead * SPREAD;
            let side = if joint.side == Some(Side::Right) {
                -1.0
            } else {
                1.0
            };
            way * Vec3::new(side, 1.0, 1.0)
        }
        JointRole::Tail => *TAIL.get(joint.bone)?,
        _ => return None,
    };
    Some(way.normalize())
}

#[cfg(test)]
mod tests;
