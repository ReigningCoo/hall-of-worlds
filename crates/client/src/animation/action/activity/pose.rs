//! A key of an activity as an action layer: both arms, the trunk leaning
//! and turned, the head bowed, and two-legged bodies crouching with their
//! feet kept under them.

use bevy::prelude::*;
use shared::body::{Role, Side};

use super::key::Key;
use crate::animation::action::layer::Action;
use crate::animation::action::limb::{aim, fold, knee, trunk};
use crate::animation::action::melee::{Arm, arm_on, trunk_of};
use crate::animation::gait::Body;

/// `key` laid on a body whose rig has `joints` joints.
pub(super) fn pose(key: &Key, body: &Body, joints: usize) -> Action {
    let at = trunk_of(body);
    let mut action = Action::new(joints, at);
    action.trunk = trunk(Side::Right, key.twist, key.lean);
    for (side, arm) in [(Side::Right, key.right), (Side::Left, key.left)] {
        put_arm(&mut action, body, side, arm);
    }
    if !body.necks.is_empty() {
        let bow = Quat::from_rotation_x(key.head / body.necks.len() as f32);
        for &neck in &body.necks {
            action.set(neck, bow);
        }
    }
    // Only a body whose legs hang from the trunk turned crouches.
    if key.crouch > 0.0 && body.upper_trunk.is_none() {
        crouch(&mut action, body, key.crouch, key.lean);
    }
    action
}

fn put_arm(action: &mut Action, body: &Body, side: Side, arm: Arm) {
    let Some(chain) = arm_on(body, side) else {
        return;
    };
    action.set(chain.joints[0], aim(side, arm.pitch, arm.out));
    if let Some(&elbow) = chain.joints.get(1) {
        action.set(elbow, fold(arm.elbow));
    }
}

/// Two legs bent to crouch by `angle` (a thigh's from hanging), the trunk
/// leaning `lean` on top: each thigh raised `angle` as seen from outside, the
/// knee bent twice that, the foot kept flat, so it stays under the hip as the
/// body is lowered.
fn crouch(action: &mut Action, body: &Body, angle: f32, lean: f32) {
    let mut drop: f32 = 0.0;
    for leg in body
        .legs
        .iter()
        .filter(|leg| leg.role == Role::Leg && !leg.upper)
    {
        // The hip turns with the leaning trunk: made up so the thigh doesn't.
        action.set(leg.joints[0], aim(leg.side, angle + lean, 0.0));
        if let Some(&bend) = leg.joints.get(1) {
            action.set(bend, knee(2.0 * angle));
        }
        if let Some(&foot) = leg.joints.get(2) {
            action.set(foot, Quat::from_rotation_x(-angle));
        }
        drop = drop.max(leg.reach * (1.0 - angle.cos()));
    }
    action.lift = Vec3::NEG_Y * drop;
}
