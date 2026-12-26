use bevy::prelude::*;
use shared::body::{Role, Side};
use shared::creature::CreatureKind;

use super::super::pose::Pose;
use super::{hold, steady};
use crate::common::Rig;
use crate::common::rig::{JointRole, WingBone};
use crate::item_art::rig_for_tests;

/// How far the left wing's first finger has turned in all, its arm swung this far.
fn swung(rig: &Rig, angle: f32) -> f32 {
    let mut pose = Pose::rest(rig.joints.len());
    let arm = rig.wing_joint(Side::Left, 0, WingBone::Arm).unwrap();
    assert_eq!(rig.joints[arm].role, JointRole::Limb(Role::Foreleg));
    pose.turns[arm] = Quat::from_rotation_x(angle);
    steady(&mut pose, rig);
    let mut at = rig.wing_joint(Side::Left, 0, WingBone::Finger(0));
    let mut whole = Quat::IDENTITY;
    while let Some(joint) = at {
        whole = pose.turns[joint] * whole;
        at = rig.joints[joint].parent;
    }
    whole.angle_between(Quat::IDENTITY)
}

#[test]
fn a_walked_wings_fingers_hardly_swing_with_its_arm() {
    let rig = rig_for_tests(CreatureKind::Wyvern);
    assert!(swung(&rig, 0.5) < 0.1);
    assert!(swung(&rig, 0.0) < 0.001);
}

#[test]
fn a_fallen_ones_wings_stay_nearly_folded() {
    let rig = rig_for_tests(CreatureKind::Wyvern);
    let mut pose = Pose::rest(rig.joints.len());
    let arm = rig.wing_joint(Side::Left, 0, WingBone::Arm).unwrap();
    pose.turns[arm] = Quat::from_rotation_z(1.0);
    hold(&mut pose, &rig);
    assert!(pose.turns[arm].angle_between(Quat::IDENTITY) < 0.25);
}
