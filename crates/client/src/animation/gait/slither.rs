//! A snake slithering (Bestiary plan PR 13): a wave running back along its
//! trunk's bones and on down its tail, moved on by how far it went
//! (`Walker::phase`), so each bend stays put on the ground as the body
//! passes through it. The forebody keeps straight, so the head holds its
//! way; the wave grows towards the tail. Standing, it lies still.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::body::Body;
use crate::animation::pose::Pose;
use crate::animation::stride::Walker;

/// How far the body bends from its way at the wave's widest (radians).
const BEND: f32 = 0.45;
/// How many waves lie along the trunk and tail at once.
const WAVES: f32 = 1.5;

/// Bends `body`'s trunk and tail as it slithers.
pub(in crate::animation) fn slither(pose: &mut Pose, body: &Body, walker: &Walker) {
    let bones: Vec<usize> = body.coils.iter().chain(&body.tail).copied().collect();
    let count = bones.len().max(1) as f32;
    // Each bone's heading from the way, from the root (straight) back; a
    // bone's own turn is its heading less the one in front's.
    let heading = |k: usize| {
        let along = k as f32 / count;
        let grows = along.sqrt();
        BEND * grows * (TAU * (walker.phase - WAVES * along)).sin() * walker.moving
    };
    let mut before = 0.0;
    for (k, &bone) in bones.iter().enumerate() {
        let now = heading(k + 1);
        pose.turn_about(bone, Vec3::Y, now - before);
        before = now;
    }
}

#[cfg(test)]
mod tests;
