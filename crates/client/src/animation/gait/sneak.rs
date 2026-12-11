//! Sneaking's crouch, laid into the walk so the legs keep stepping: hips and
//! knees bent with the body lowered so the feet stay down, the trunk leaning
//! forwards with the head kept up, the arms a little raised and out from the
//! body with the elbows bent, the hands before the belly. Cartoonish, so it reads at a glance. Two-legged
//! bodies crouch fully; any other only lowers itself.

use bevy::prelude::*;
use shared::body::{Role, Side};

use super::body::Body;
use super::crouch::{crouch_drop, crouched_leg};
use crate::animation::action::layer::Action;
use crate::animation::action::limb::{aim, fold, sign, trunk};
use crate::animation::pose::Pose;
use crate::common::Rig;

/// The thighs raised from hanging while sneaking (radians).
pub(in crate::animation) const BEND: f32 = 0.45;
/// The trunk leaning forwards, and how much of that the neck takes back so the
/// head looks ahead (radians).
const LEAN: f32 = 0.35;
const HEAD_UP: f32 = 0.8;
/// The arms raised forwards, swung a little round to their sides and lifted out
/// from the body so the elbows stand clear of it, the elbows bent (radians).
const ARM_PITCH: f32 = 0.375;
const ARM_OUT: f32 = 0.35;
const ARM_SPREAD: f32 = 0.35;
const ELBOW: f32 = 1.1;
/// How far a body that doesn't crouch lowers itself, as a share of its legs.
const LOWER: f32 = 0.12;
/// How much of walking's arm swing is kept while sneaking.
pub(in crate::animation) const ARM_SWING: f32 = 0.35;
/// How much higher steps lift while sneaking (tiptoeing).
pub(in crate::animation) const LIFT: f32 = 0.6;

/// Whether a body crouches fully: two hanging legs and a trunk of its own.
pub(in crate::animation) fn crouches(body: &Body) -> bool {
    body.upper_trunk.is_none() && legs(body).count() == 2
}

/// The legs a crouch bends.
fn legs(body: &Body) -> impl Iterator<Item = &super::body::Chain> {
    (body.legs.iter()).filter(|leg| leg.role == Role::Leg && !leg.upper)
}

/// Lays the crouch into `pose` (a walk) by `weight`, 0 to 1.
pub(in crate::animation) fn sneak(pose: &mut Pose, body: &Body, rig: &Rig, weight: f32) {
    if weight <= 0.0 {
        return;
    }
    if !crouches(body) {
        pose.lift.y -= LOWER * body.reach * weight;
        return;
    }
    // The trunk leant, the legs kept as the walk had them.
    let mut lean = Action::new(pose.turns.len(), 0);
    lean.trunk = trunk(Side::Right, 0.0, LEAN);
    lean.over(pose, rig, weight);
    let angle = BEND * weight;
    let mut drop: f32 = 0.0;
    for leg in legs(body) {
        // Laid on the walk's swing, in the hip's own place.
        for (&joint, turn) in leg.joints.iter().zip(crouched_leg(leg.side, angle, angle)) {
            pose.turn(joint, turn);
        }
        drop = drop.max(crouch_drop(leg.reach, angle));
    }
    pose.lift.y -= drop;
    for &neck in &body.necks {
        let back = -LEAN * HEAD_UP * weight / body.necks.len() as f32;
        pose.turn_about(neck, Vec3::X, back);
    }
    for arm in (body.arms.iter()).filter(|arm| arm.role == Role::Arm && arm.nth == 0) {
        // Lifted out to its own side (towards +x on the left) after being raised.
        let spread = Quat::from_rotation_z(ARM_SPREAD * sign(arm.side));
        let raised = Quat::IDENTITY.slerp(spread * aim(arm.side, ARM_PITCH, ARM_OUT), weight);
        pose.turns[arm.joints[0]] = (raised * pose.turns[arm.joints[0]]).normalize();
        if let Some(&elbow) = arm.joints.get(1) {
            pose.turn(elbow, fold(ELBOW * weight));
        }
    }
}

/// A two-legged leg's reach while crouching by `weight`: the foot nearer the
/// hip, so a stride is swung further to keep it from sliding.
pub(in crate::animation) fn crouched_reach(reach: f32, weight: f32) -> f32 {
    reach * (BEND * weight).cos()
}

#[cfg(test)]
mod tests;
