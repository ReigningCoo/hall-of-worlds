//! A mute swan's wings raised over its back (`busking`).

use bevy::prelude::*;

use crate::animation::pose::Pose;
use crate::common::Rig;
use crate::common::rig::{JointRole, WingBone};

/// How far, in turns about the wing's own ways: the whole wing up behind and in over the
/// back, its long feathers further up and over.
const UP: f32 = 0.5;
const IN: f32 = 0.2;
const FEATHERS: f32 = 0.15;
/// How far the neck is drawn back, and the head bent down to look ahead still.
const BACK: f32 = -0.42;
const DOWN: f32 = 0.5;

/// Lifts the folded wings into two sails over the back, the neck drawn back between.
pub(super) fn raise(pose: &mut Pose, rig: &Rig, share: f32) {
    if share <= 0.0 {
        return;
    }
    for (at, joint) in rig.joints.iter().enumerate() {
        let side = joint.side.map_or(0.0, |side| side.sign() as f32);
        match joint.role {
            JointRole::Feathered(WingBone::Arm) => {
                pose.turn_about(at, Vec3::Z, side * IN * share);
                pose.turn_about(at, Vec3::X, UP * share);
            }
            // Alike, so the feathers stay one sheet.
            JointRole::Feathered(WingBone::Inner | WingBone::Outer) => {
                pose.turn_about(at, Vec3::X, FEATHERS * share);
                pose.turn_about(at, Vec3::Z, side * FEATHERS * share);
            }
            JointRole::Neck => pose.turn_about(at, Vec3::X, BACK * share),
            JointRole::Head => pose.turn_about(at, Vec3::X, DOWN * share),
            _ => {}
        }
    }
}
