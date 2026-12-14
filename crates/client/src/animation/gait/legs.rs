//! Legs through their strides: two legs taking turns; four walking one after another
//! or trotting in diagonal pairs; many legs in alternating waves. Each swings from
//! its hip so its foot keeps pace with the ground, and bends to lift it on the way
//! forwards.

use bevy::prelude::*;
use shared::body::Role;

use super::body::{Body, Chain};
use super::sneak::{LIFT as SNEAK_LIFT, crouched_reach, crouches};
use super::step::{leg_at, stride_length, stride_shape, swing_for};
use crate::animation::pose::Pose;
use crate::animation::stride::Walker;

/// How much quicker than `Walker::moving` a lifted foot's lift comes in: a
/// foot lifts at once to step off, so it never drags forwards on the ground.
const LIFT_EASE: f32 = 4.0;
/// How far through a stride an ambler's foreleg follows the hind leg on its side.
const AMBLE_LAG: f32 = 0.12;
/// More pairs of jointed legs than this walk in one travelling wave.
const WAVE_FROM: usize = 4;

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
/// pairs, or amble on flat soles, each foreleg just after the hind leg on its
/// side, or sprawl in diagonal pairs always; up to four pairs of legs alternate
/// along each side and across, in a slight wave; more (a centipede's) ripple in
/// one wave along each side, the two sides half a stride apart.
fn lag(chain: &Chain, trot: f32, amble: bool, pairs: usize) -> f32 {
    let side = chain.side_index() as f32 * 0.5;
    match chain.role {
        Role::Foreleg if chain.sprawl => side + 0.5,
        Role::Foreleg if amble => side + AMBLE_LAG,
        Role::Foreleg => side + 0.25 + 0.25 * trot,
        Role::JointedLeg if pairs > WAVE_FROM => side + chain.nth as f32 / pairs as f32,
        Role::JointedLeg => {
            ((chain.nth + chain.side_index()) % 2) as f32 * 0.5 + chain.nth as f32 * 0.06
        }
        _ => side,
    }
}

/// Each leg's angle from upright, forwards positive (radians), by `body.legs`' order,
/// for the arms to swing against.
pub(in crate::animation) type LegAngles = Vec<f32>;

/// Swings every leg for the walker's stride (or its settling, once stopped), and
/// lowers the body as far as its legs on the ground reach down at their angles.
/// A planted leg's angle is never eased (its foot would slide); only how far a
/// foot lifts follows `Walker::moving`. Each leg's sine and lift go into `legs`.
pub(in crate::animation) fn step_legs(
    pose: &mut Pose,
    body: &Body,
    walker: &Walker,
    legs: &mut Vec<(f32, f32)>,
) -> LegAngles {
    let pace = walker.pace;
    let (duty, _) = stride_shape(pace);
    let stride = stride_length(body.reach, pace);
    let crouching = crouches(body);
    let mut angles = Vec::with_capacity(body.legs.len());
    let pairs = (body.legs.iter())
        .filter(|leg| leg.role == Role::JointedLeg && leg.side_index() == 0 && !leg.upper)
        .count();
    let (mut lowered, mut planted) = (0.0, 0.0);
    legs.clear();
    for (nth, leg) in body.legs.iter().enumerate() {
        let reach = match crouching && leg.role == Role::Leg {
            true => crouched_reach(leg.reach, walker.sneak),
            false => leg.reach,
        };
        let swing = swing_for(stride, duty, reach);
        let (sine, lift) = match &walker.settle {
            Some(settle) => settle.leg(nth),
            None => {
                let (sine, lift) = leg_at(
                    walker.phase - lag(leg, walker.trot, body.amble, pairs),
                    duty,
                    swing,
                );
                (sine, lift * (walker.moving * LIFT_EASE).min(1.0))
            }
        };
        legs.push((sine, lift));
        let angle = sine.clamp(-1.0, 1.0).asin();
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
        let bend = (0.5 + swing) * (1.0 + SNEAK_LIFT * walker.sneak);
        for (&joint, &share) in leg.joints.iter().zip(bends(leg.role)) {
            pose.turn_about(joint, Vec3::X, share * bend * lift);
        }
        if lift == 0.0 && !leg.upper {
            lowered += reach * (1.0 - angle.cos());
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

#[cfg(test)]
mod tests;
