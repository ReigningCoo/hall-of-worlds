//! Standing still without being frozen: breathing (the shoulders and neck rising and
//! falling), a slow sway, a glance about, a tail's swish and a floating eye's bob
//! (as much moving as not). Each model keeps its own
//! time (`Walker::seed`). Reduce Motion turns all of it off (owner, 2026-12-07); it
//! fades as a model walks, but for the tail.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::gait::Body;
use super::pose::Pose;

/// Seconds a breath, a sway, a glance and a swish take.
const BREATH: f32 = 3.5;
const SWAY: f32 = 7.0;
const GLANCE: f32 = 11.0;
const SWISH: f32 = 3.0;
/// Seconds a floating eye's bob takes, and how far it rises and sinks (model mm).
const BOB: f32 = 2.8;
const BOB_MM: f32 = 45.0;

/// The idle pose at `seconds` (real time), `weight` of it (0 none, 1 standing).
pub(super) fn idle(body: &Body, joints: usize, seconds: f32, seed: f32, weight: f32) -> Pose {
    let mut pose = Pose::rest(joints);
    let wave = |period: f32, offset: f32| (TAU * seconds / period + seed + offset).sin();
    let breath = wave(BREATH, 0.0) * weight;
    for arm in &body.arms {
        // Out a little as the chest fills.
        let outwards = match arm.side_index() {
            0 => 1.0,
            _ => -1.0,
        };
        pose.turn_about(arm.joints[0], Vec3::Z, outwards * 0.02 * breath);
    }
    let sway = wave(SWAY, 1.0) * weight;
    if let Some(upper) = body.upper_trunk {
        pose.turn_about(upper, Vec3::Z, 0.015 * sway);
        pose.turn_about(upper, Vec3::X, -0.01 * breath);
    }
    for &neck in &body.necks {
        pose.turn_about(neck, Vec3::X, 0.015 * breath);
        pose.turn_about(neck, Vec3::Z, 0.02 * sway);
    }
    let glance = wave(GLANCE, 2.0) * weight;
    for &head in &body.heads {
        pose.turn_about(head, Vec3::Y, 0.08 * glance);
    }
    for (bone, &tail) in body.tail.iter().enumerate() {
        let swish = wave(SWISH, -0.7 * bone as f32);
        pose.turn_about(tail, Vec3::Y, 0.15 * swish);
    }
    if body.floating {
        pose.lift.y += BOB_MM * wave(BOB, 3.0);
    }
    pose
}
