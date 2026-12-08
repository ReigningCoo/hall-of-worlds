//! The head and tail as a body walks: a bird's head held still and then thrust
//! forwards each step, a beast's nodding with its stride, a tail trailing and
//! swaying.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::body::Body;
use crate::animation::pose::Pose;
use crate::animation::stride::Walker;

/// How far a bird's neck reaches forwards and back each step (radians).
const BOB: f32 = 0.3;
/// How far of each step a bird's head is held back before it darts forwards.
const HOLD: f32 = 0.75;
/// A four-legged beast's nod, twice a stride (radians).
const NOD: f32 = 0.05;
/// A tail's sway with the stride, and how far it is lifted to trail (radians).
const TAIL_SWAY: f32 = 0.08;
const TAIL_LIFT: f32 = 0.1;

pub(in crate::animation) fn head_and_tail(pose: &mut Pose, body: &Body, walker: &Walker) {
    let phase = walker.phase;
    if body.bird {
        // Two steps a stride: the head stays where it is as the body passes under
        // it (reaching from forwards to back), then darts forwards.
        let step = (phase * 2.0).rem_euclid(1.0);
        let reach = match step < HOLD {
            true => 1.0 - 2.0 * step / HOLD,
            false => -1.0 + 2.0 * (step - HOLD) / (1.0 - HOLD),
        };
        for &neck in &body.necks {
            pose.turn_about(neck, Vec3::X, BOB * reach);
        }
        // The head kept level.
        for &head in &body.heads {
            pose.turn_about(head, Vec3::X, -BOB * reach);
        }
    } else if body.legs.len() >= 4 && body.upper_trunk.is_none() {
        let nod = NOD * (2.0 * TAU * phase).sin();
        for &neck in &body.necks {
            pose.turn_about(neck, Vec3::X, nod);
        }
    }
    for (bone, &tail) in body.tail.iter().enumerate() {
        let sway = (TAU * phase - 0.7 * bone as f32).sin() * TAIL_SWAY;
        pose.turn_about(tail, Vec3::Y, sway);
        if bone == 0 {
            pose.turn_about(tail, Vec3::X, TAIL_LIFT * walker.pace.min(3.0) / 3.0);
        }
    }
}
