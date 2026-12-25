//! A drider or a scorpion man dying: its lower body drops onto its belly with its legs
//! gone limp along the ground, and its upper body falls forwards over the front of it. On its
//! side its legs would hold it up off the ground.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use shared::body::{Role, Side};

use super::pointed::point_bones;
use crate::animation::pose::Pose;
use crate::common::Rig;
use crate::common::rig::{JointRole, RigJoint};

/// How far off the ground the middle of a limp leg's or tail's bones lies, and of a
/// head, in millimetres.
const LEG_LIES: f32 = 45.0;
const TAIL_LIES: f32 = 80.0;
const HEAD_LIES: f32 = 130.0;
/// The steepest a bone goes down to the ground (its share straight down).
const STEEPEST: f32 = 0.95;

/// The pose this far through its fall (0 standing, 1 lying), its belly `belly` above
/// the ground as it stands.
pub(super) fn sunk(pose: &mut Pose, rig: &Rig, belly: f32, fallen: f32) {
    let gone = |from: f32, to: f32| {
        let share = ((fallen - from) / (to - from)).clamp(0.0, 1.0);
        share * share * (3.0 - 2.0 * share)
    };
    pose.lift.y = -belly * gone(0.0, 0.7);
    let ways = lying_ways(rig, belly);
    // The legs give way as it drops; the person falls after.
    let legs = gone(0.0, 0.7);
    let person = gone(0.25, 1.0);
    let mut upper = pose.clone();
    point_bones(&mut upper, rig, person, |at, _| ways[at]);
    point_bones(pose, rig, legs, |at, _| ways[at]);
    for (at, joint) in rig.joints.iter().enumerate() {
        if joint.upper {
            pose.turns[at] = upper.turns[at];
        }
    }
}

/// Which way each bone that has a way of its own lies in the end, as the body stands:
/// each limb's and the tail's down to the ground from where the one before ends.
fn lying_ways(rig: &Rig, belly: f32) -> Vec<Option<Vec3>> {
    // How high each bone ends.
    let mut ends = vec![0.0; rig.joints.len()];
    let mut ways = vec![None; rig.joints.len()];
    for (at, joint) in rig.joints.iter().enumerate() {
        let lies = match joint.role {
            JointRole::Limb(Role::JointedLeg) => LEG_LIES,
            JointRole::Tail => TAIL_LIES,
            JointRole::Trunk if joint.upper => HEAD_LIES,
            _ => continue,
        };
        // Bones after a limb's or tail's first begin where the one before ends.
        let high = match joint.parent {
            Some(parent) if joint.bone > 0 => ends[parent],
            _ => joint.from.y - belly,
        };
        let long = match joint.role {
            // Down to where its head lies.
            JointRole::Trunk => reach(rig, joint),
            _ => joint.from.distance(joint.to),
        };
        let down = ((high - lies) / long.max(1.0)).clamp(0.0, STEEPEST);
        ends[at] = high - down * long;
        let level = level_way(rig, joint) * (1.0 - down * down).sqrt();
        ways[at] = Some(Vec3::new(level.x, -down, level.z));
    }
    ways
}

/// From an upper body's hips to the top of its head.
fn reach(rig: &Rig, trunk: &RigJoint) -> f32 {
    (rig.joints.iter())
        .find(|joint| joint.upper && joint.role == JointRole::Head)
        .map_or(trunk.to, |head| head.to)
        .distance(trunk.from)
}

/// Which way along the ground a bone lies.
fn level_way(rig: &Rig, joint: &RigJoint) -> Vec3 {
    let side = if joint.side == Some(Side::Right) {
        -1.0
    } else {
        1.0
    };
    let bone = joint.bone.min(2);
    let turn = match joint.role {
        JointRole::Limb(_) => {
            // Out as far forwards or back as its leg was, then curling back.
            let hip = (rig.joints.iter())
                .find(|hip| {
                    hip.role == joint.role
                        && hip.side == joint.side
                        && hip.nth == joint.nth
                        && hip.bone == 0
                })
                .unwrap_or(joint);
            let ahead = (hip.to - hip.from).normalize_or(Vec3::X).z;
            [0.0, 0.7, 1.5][bone] - ahead
        }
        // Behind it, curving to its left.
        JointRole::Tail => FRAC_PI_2 - [0.0, 0.25, 0.7][bone],
        // The person: forwards, a little to its left.
        _ => -FRAC_PI_2 + 0.25,
    };
    // 0 out to the side, a quarter turn straight back.
    Vec3::new(turn.cos() * side, 0.0, -turn.sin())
}

#[cfg(test)]
mod tests;
