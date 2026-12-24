//! A snake (Bestiary plan PR 13): always lying in curves, a wave running back along its
//! trunk's bones and on down its tail, moved on by how far it went (`Walker::phase`), so
//! each bend stays put on the ground as the body passes through it. The forebody keeps
//! straight, so the head holds its way, weaving a little from side to side. Standing, it keeps the bends it stopped in, drawn
//! up a little closer; dead, it lies in them on its back.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::body::Body;
use crate::animation::pose::Pose;
use crate::animation::stride::Walker;

/// How far the body bends from its way at the wave's widest (radians), as it slithers and
/// as it lies.
const BEND: f32 = 0.9;
const LYING: f32 = 1.12;
/// How many waves lie along the trunk and tail at once.
const WAVES: f32 = 1.5;
/// How far back along it the wave has come to its widest.
const WIDEST: f32 = 0.3;
/// How much shorter a body bent this far is than straight.
const DRAWN_IN: f32 = 0.82;

/// How far a snake this long goes while one wave passes down it.
pub(super) fn wave_length(long: f32) -> f32 {
    long * DRAWN_IN / WAVES
}

/// Bends `body`'s trunk and tail as it slithers or lies.
pub(in crate::animation) fn slither(pose: &mut Pose, body: &Body, walker: &Walker) {
    lie(pose, body, walker, 0.0);
}

/// The same, each bone turned this far over about its own length (radians).
pub(in crate::animation) fn lie(pose: &mut Pose, body: &Body, walker: &Walker, over: f32) {
    let bones: Vec<usize> = body.coils.iter().chain(&body.tail).copied().collect();
    let count = bones.len().max(1) as f32;
    let bend = LYING + (BEND - LYING) * walker.moving;
    // No two lie alike.
    let phase = walker.phase + walker.seed / TAU;
    // Each bone's heading from the way, from the root (straight) back; a
    // bone's own turn is its heading less the one in front's.
    let heading = |k: usize| {
        let along = k as f32 / count;
        let grows = (along / WIDEST).min(1.0);
        bend * grows * (2.0 - grows) * (TAU * (phase - WAVES * along)).sin()
    };
    let rolled = Quat::from_rotation_z(over);
    pose.turn(0, rolled);
    let mut before = rolled;
    // How far to the side of the head each bone ends, and all of them together.
    let bone_long = body.wave.unwrap_or(0.0) * WAVES / DRAWN_IN / (count + 1.0);
    let (mut aside, mut all) = (0.0, 0.0);
    for (k, &bone) in bones.iter().enumerate() {
        aside -= heading(k + 1).sin() * bone_long;
        all += aside;
        let now = Quat::from_rotation_y(heading(k + 1)) * rolled;
        pose.turn(bone, before.inverse() * now);
        before = now;
    }
    // Its bends to both sides of its place: its head weaves instead.
    pose.lift.x = -all / (count + 1.0);
}

#[cfg(test)]
mod tests;
