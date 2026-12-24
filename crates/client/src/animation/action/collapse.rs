//! A creature dying, "strings cut" (combat feedback plan PR 6): the knees
//! buckle and the body drops, the trunk and head slump and the arms hang
//! loose, while `view3d` tips it over onto its side (`common::Lying`). It
//! stays so, lying limp. Angles in radians.

use bevy::prelude::*;
use shared::body::Role;

use super::layer::Action;
use super::limb::{aim, fold, knee, trunk};
use super::melee::trunk_of;
use crate::animation::gait::Body;

/// How much of the collapse has buckled the knees, by how far through it is
/// (`Lying::fallen`): all of it by two fifths of the way, eased out.
fn buckled(fallen: f32) -> f32 {
    let share = (fallen / 0.4).clamp(0.0, 1.0);
    1.0 - (1.0 - share) * (1.0 - share)
}

/// The collapse `fallen` of the way through (0 standing, 1 lying), for a
/// body whose rig has `joints` joints.
pub(in crate::animation) fn collapse_pose(body: &Body, joints: usize, fallen: f32) -> Action {
    let b = buckled(fallen);
    let mut action = Action::new(joints, trunk_of(body));
    if body.wave.is_some() {
        // A snake turns over where it lies (`fall`).
        return action;
    }
    for leg in &body.legs {
        let forelimb = leg.role == Role::Foreleg;
        // Hanging legs fold under: the thigh forwards, the knee back (a
        // foreleg's knee folds the other way).
        let thigh = match forelimb {
            true => -0.3 * b,
            false => 0.9 * b,
        };
        if let Some(&hip) = leg.joints.first() {
            action.set(hip, aim(leg.side, thigh, 0.1 * b));
        }
        if let Some(&bend) = leg.joints.get(1) {
            let turn = match forelimb {
                true => fold(1.4 * b),
                false => knee(1.7 * b),
            };
            action.set(bend, turn);
        }
    }
    for arm in &body.arms {
        if let Some(&shoulder) = arm.joints.first() {
            action.set(shoulder, aim(arm.side, 0.25 * b, 0.35 * b));
        }
        if let Some(&elbow) = arm.joints.get(1) {
            action.set(elbow, fold(0.5 * b));
        }
    }
    action.trunk = trunk(shared::body::Side::Left, 0.15 * b, 0.45 * b);
    for &at in body.necks.iter().chain(&body.heads) {
        action.set(at, Quat::from_rotation_x(0.35 * b));
    }
    // Dropping as the knees go: a good part of the legs' height.
    // (A snake lies on the ground already.)
    let drop = if body.slither { 0.0 } else { 0.4 * body.reach };
    action.lift = Vec3::new(0.0, -drop * b, 0.0);
    action
}
