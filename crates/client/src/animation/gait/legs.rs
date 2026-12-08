//! Legs through their strides: two legs taking turns; four walking one after another
//! or trotting in diagonal pairs; many legs in alternating waves. Each swings from
//! its hip so its foot keeps pace with the ground, and bends to lift it on the way
//! forwards.

use bevy::prelude::*;
use shared::body::Role;

use super::body::{Body, Chain};
use super::step::{leg_at, stride_length, stride_shape, swing_for};
use crate::animation::pose::Pose;
use crate::animation::stride::Walker;

/// How much each bone of a hanging leg bends as its foot lifts, from the hip down,
/// in radians at the top of the swing (positive turns the bone's end backwards).
fn bends(role: Role) -> &'static [f32] {
    match role {
        // Hip forwards, knee back, foot level again.
        Role::Leg => &[-0.35, 1.0, -0.55],
        // Shoulder, elbow, the knee folding the cannon back, the hoof after it.
        Role::Foreleg => &[-0.15, 0.25, 1.0, 0.4],
        // Stifle, hock folding the cannon forwards under the body, the hoof.
        Role::Hindleg => &[-0.2, 0.6, -0.9, 0.5],
        _ => &[],
    }
}

/// How far through its own stride a leg is behind the body's: two legs take
/// turns; four walk one after another (hind, fore, hind, fore) or trot in diagonal
/// pairs; many legs alternate along each side and across, in a slight wave.
fn lag(chain: &Chain, trot: f32) -> f32 {
    let side = chain.side_index() as f32 * 0.5;
    match chain.role {
        Role::Foreleg => side + 0.25 + 0.25 * trot,
        Role::JointedLeg => {
            ((chain.nth + chain.side_index()) % 2) as f32 * 0.5 + chain.nth as f32 * 0.06
        }
        _ => side,
    }
}

/// Each leg's angle from upright, forwards positive (radians), by `body.legs`' order,
/// for the arms to swing against.
pub(in crate::animation) type LegAngles = Vec<f32>;

/// Swings every leg for the walker's stride, and lowers the body as far as its legs
/// on the ground reach down at their angles.
pub(in crate::animation) fn step_legs(pose: &mut Pose, body: &Body, walker: &Walker) -> LegAngles {
    let pace = walker.pace;
    let (duty, _) = stride_shape(pace);
    let stride = stride_length(body.reach, pace);
    let mut angles = Vec::with_capacity(body.legs.len());
    let (mut lowered, mut planted) = (0.0, 0.0);
    for leg in &body.legs {
        let swing = swing_for(stride, duty, leg.reach);
        let at = walker.phase - lag(leg, walker.trot);
        let (sine, lift) = leg_at(at, duty, swing);
        let angle = sine.asin();
        angles.push(angle);
        let first = leg.joints[0];
        // Forwards about the axis across its way out (across the body for a hanging
        // leg); raised by turning up about the axis along it.
        let across = leg
            .out
            .cross(Vec3::Z)
            .try_normalize()
            .unwrap_or(Vec3::NEG_X);
        pose.turn_about(first, across, angle);
        if leg.spreads() {
            let up = leg.out.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::Z);
            pose.turn_about(first, up, lift * 0.35);
            continue;
        }
        let bend = 0.5 + swing;
        for (&joint, &share) in leg.joints.iter().zip(bends(leg.role)) {
            pose.turn_about(joint, Vec3::X, share * bend * lift);
        }
        if lift == 0.0 && !leg.upper {
            lowered += leg.reach * (1.0 - angle.cos());
            planted += 1.0;
        }
    }
    if planted > 0.0 {
        // Four legs bend at the knee and take some of it; two take it at the hips.
        let share = if body.legs.len() > 2 { 0.5 } else { 1.0 };
        pose.lift.y -= share * lowered / planted;
    }
    angles
}
