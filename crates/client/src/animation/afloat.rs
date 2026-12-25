//! Someone in deep water, who can only be there swimming: a beast sunk to its
//! back, its legs going on as they walk; a person upright to the chin while they
//! keep still, and stretched out along the top as they go, arms pulling in turn.
//! Only the pose: where it may go is the server's. A fish has its own way of
//! swimming (`gait::swim`) and a mute swan its own way of floating (`swan`).

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use shared::body::{Role, Side};
use shared::dungeon::Level;

use super::action::limb::aim;
use super::gait::Body;
use super::pose::Pose;
use super::stride::Walker;
use crate::common::Rig;
use crate::dungeon_map::SURFACE_DROP;
use crate::view3d::MODEL_SCALE;

/// How far under the water a beast's spine at the hips is, and a swimming
/// person's hips, in millimetres.
const SPINE_UNDER: f32 = 40.0;
const HIPS_UNDER: f32 = 90.0;
/// How far over the water a person keeping still has their chin.
const CHIN_OVER: f32 = 40.0;
/// Seconds to go down into the water or come up out of it.
const SETTLE_SECONDS: f32 = 0.35;
/// How far a swimmer leans from upright, and how much of that the neck takes
/// back to look ahead (radians).
const STRETCHED: f32 = 1.35;
const LOOKS_UP: f32 = 0.9;
/// How far a still person's arms are out from their sides, how far they
/// scull, and how many times a second.
const ARMS_OUT: f32 = 1.0;
const SCULL: f32 = 0.25;
const SCULLS: f32 = 0.6;
/// How much of a walk's stride is left in the kick.
const KICK: f32 = 0.4;

/// Whether someone in this cell swims: deep water, but not a channel one cell
/// wide, which is jumped.
pub(super) fn out_of_depth(level: &Level, x: i64, y: i64) -> bool {
    let deep = |dx: i64, dy: i64| level.cell(x + dx, y + dy).is_deep_water();
    deep(0, 0) && (deep(-1, 0) || deep(1, 0)) && (deep(0, -1) || deep(0, 1))
}

/// Whether it is in deep water this frame, and the time.
#[derive(Clone, Copy)]
pub(super) struct InWater {
    pub deep: bool,
    pub seconds: f32,
    pub now: f32,
}

/// Eases it into the water or out, and lays the pose over `pose`; `free` is how
/// little its arms are busy with anything else. How much it swims rather than
/// stands: 0 to 1.
pub(super) fn float(
    pose: &mut Pose,
    (rig, body): (&Rig, &Body),
    walker: &mut Walker,
    water: InWater,
    free: f32,
) -> f32 {
    let step = water.seconds / SETTLE_SECONDS;
    let to = f32::from(u8::from(water.deep));
    walker.afloat += (to - walker.afloat).clamp(-step, step);
    let share = walker.afloat * walker.afloat * (3.0 - 2.0 * walker.afloat);
    if share <= 0.0 {
        return 0.0;
    }
    let level = -SURFACE_DROP / MODEL_SCALE;
    let hips = rig.joints[0].from.y;
    let person = body.upper_trunk.is_none() && body.arms.iter().any(|arm| arm.role == Role::Arm);
    let chin = body.heads.first().map(|&head| rig.joints[head].from.y);
    let (Some(chin), true) = (chin, person) else {
        pose.lift.y += (level - SPINE_UNDER - hips) * share;
        return share;
    };
    let going = walker.moving;
    let still = level + CHIN_OVER - chin;
    let stretched = level - HIPS_UNDER - hips;
    pose.lift.y += (still + (stretched - still) * going) * share;

    let lean = Quat::from_rotation_x(STRETCHED * going * share);
    pose.turns[0] = (lean * pose.turns[0]).normalize();
    for &neck in &body.necks {
        let back = LOOKS_UP * going * share / body.necks.len() as f32;
        pose.turn_about(neck, Vec3::X, -back);
    }
    for leg in body.legs.iter().filter(|leg| !leg.upper) {
        for &joint in &leg.joints {
            let less = (1.0 - KICK) * share;
            pose.turns[joint] = pose.turns[joint].slerp(Quat::IDENTITY, less);
        }
    }
    for arm in body.arms.iter().filter(|arm| arm.role == Role::Arm) {
        let turned = match arm.side {
            Side::Left => 0.0,
            _ => PI,
        };
        // Reaching ahead, down through the water to the hip, and back over it.
        let pulling = aim(arm.side, PI - (TAU * walker.phase + turned), 0.0);
        let sculls = SCULL * (water.now * SCULLS * TAU + walker.seed).sin();
        let sculling = aim(arm.side, ARMS_OUT, PI / 2.0 + sculls);
        let to = sculling.slerp(pulling, going);
        let first = arm.joints[0];
        pose.turns[first] = pose.turns[first].slerp(to, share * free);
        for &joint in &arm.joints[1..] {
            pose.turns[joint] = pose.turns[joint].slerp(Quat::IDENTITY, share * free);
        }
    }
    share
}

#[cfg(test)]
mod tests;
