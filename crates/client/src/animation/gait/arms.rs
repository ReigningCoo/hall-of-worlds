//! Arms swinging against the legs as they walk: each forwards with the other side's
//! leg, the elbow a little bent, more on the swing forwards.

use bevy::prelude::*;
use shared::body::Role;

use super::body::{Body, Chain};
use super::legs::LegAngles;
use crate::animation::pose::Pose;

/// How far an arm swings for its leg's swing.
const SWING: f32 = 0.8;
/// The elbow's bend while walking, and more as the arm comes forwards (radians).
const ELBOW: f32 = 0.2;
const ELBOW_FORWARD: f32 = 0.5;

/// The leg an arm swings against: the other side's, a person's legs first, then a
/// beast's hind legs, then a many-legged body's front pair.
fn partner(arm: &Chain, body: &Body) -> Option<usize> {
    let other = 1 - arm.side_index();
    [Role::Leg, Role::Hindleg, Role::JointedLeg]
        .into_iter()
        .find_map(|role| {
            body.legs
                .iter()
                .position(|leg| leg.role == role && leg.side_index() == other && leg.nth == 0)
        })
}

pub(in crate::animation) fn swing_arms(pose: &mut Pose, body: &Body, legs: &LegAngles) {
    for arm in &body.arms {
        let Some(leg) = partner(arm, body) else {
            continue;
        };
        let angle = legs[leg] * SWING;
        pose.turn_about(arm.joints[0], Vec3::X, -angle);
        if let Some(&elbow) = arm.joints.get(1) {
            pose.turn_about(elbow, Vec3::X, -(ELBOW + ELBOW_FORWARD * angle.max(0.0)));
        }
    }
}
