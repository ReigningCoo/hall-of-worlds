//! A mute swan going for someone: reared up off its feet's line, its neck arched
//! forwards and down at them, between wings beating wide open (`flight::wings`).

use bevy::prelude::*;
use shared::body::Role;

use crate::animation::pose::Pose;
use crate::common::Rig;
use crate::common::rig::JointRole;

/// How far, in turns: the chest up, over the wings' levelling of it; the legs under it
/// again; the neck forwards and the head on down.
const REAR: f32 = -0.75;
const LEGS: f32 = -0.24;
const NECK: f32 = 1.15;
const HEAD: f32 = 0.35;

/// On top of its opened wings.
pub(super) fn lunge(pose: &mut Pose, rig: &Rig, share: f32) {
    for (at, joint) in rig.joints.iter().enumerate() {
        let turn = match joint.role {
            _ if at == 0 => REAR,
            JointRole::Limb(Role::Leg) if joint.bone == 0 => LEGS,
            JointRole::Neck => NECK,
            JointRole::Head => HEAD,
            _ => continue,
        };
        pose.turn_about(at, Vec3::X, turn * share);
    }
}
