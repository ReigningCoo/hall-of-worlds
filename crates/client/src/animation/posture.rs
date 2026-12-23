//! How a people carries itself (`common::rig::Posture`), laid over everything else it
//! does: the trunk leant with the head kept up, while the legs and arms go on pointing
//! where they did; and, while nothing is done with them, knees and elbows a little bent.

use bevy::prelude::*;
use shared::body::Role;

use super::action::limb::{fold, sign};
use super::gait::Body;
use super::gait::crouch::{crouch_drop, crouched_leg};
use super::pose::Pose;
use crate::common::Rig;
use crate::common::rig::JointRole;

/// Lays it over `pose`; `free` is how little its limbs are busy with anything (1 only
/// standing or walking).
pub(super) fn carry(pose: &mut Pose, body: &Body, rig: &Rig, free: f32) {
    let posture = rig.posture;
    if body.upper_trunk.is_some() || posture == Default::default() {
        return;
    }
    // Half as far when busy, or sitting would fold the hips more than clothes can.
    let leant = posture.lean * (0.5 + 0.5 * free);
    lean(pose, rig, leant);
    for &neck in &body.necks {
        let back = -leant * posture.head_up / body.necks.len() as f32;
        pose.turn_about(neck, Vec3::X, back);
    }
    let knees = posture.knees * free;
    let mut drop: f32 = 0.0;
    for leg in (body.legs.iter()).filter(|leg| leg.role == Role::Leg && !leg.upper) {
        for (&joint, turn) in leg.joints.iter().zip(crouched_leg(leg.side, knees, knees)) {
            pose.turn(joint, turn);
        }
        drop = drop.max(crouch_drop(leg.reach, knees));
    }
    pose.lift.y -= drop;
    for arm in (body.arms.iter()).filter(|arm| arm.role == Role::Arm && arm.nth == 0) {
        let (forward, elbow) = (posture.arms_forward * free, posture.elbows * free);
        let out = Quat::from_rotation_z(posture.arms_out * free * sign(arm.side));
        let first = arm.joints[0];
        pose.turns[first] = (out * fold(forward) * pose.turns[first]).normalize();
        if let [_, fore, hand, ..] = arm.joints[..] {
            pose.turn(fore, fold(elbow));
            // Whatever it holds stays as upright as it was.
            pose.turn(hand, fold(-(forward + elbow) * 0.4));
        }
    }
}

/// The trunk leant this far forwards, every limb and the tail pointing as before.
fn lean(pose: &mut Pose, rig: &Rig, angle: f32) {
    let Some(old) = pose.turns.first().copied() else {
        return;
    };
    let new = (Quat::from_rotation_x(angle) * old).normalize();
    pose.turns[0] = new;
    let undo = new.inverse() * old;
    for (at, joint) in rig.joints.iter().enumerate() {
        if joint.parent == Some(0) && matches!(joint.role, JointRole::Limb(_) | JointRole::Tail) {
            pose.turns[at] = (undo * pose.turns[at]).normalize();
        }
    }
}

#[cfg(test)]
mod tests;
