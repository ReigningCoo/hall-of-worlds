//! A fish swimming (Bestiary plan PR 19): a wave running back along its
//! trunk's bones (the chain a snake's has, `item_art`'s coils), moved on by
//! how far it went (`Walker::phase`). Unlike a snake's slither, the head and
//! forebody hardly move and the wave grows sharply towards the tail, where
//! the tail fin beats from side to side; less than one wave lies along the
//! body. Standing, it holds still.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::body::Body;
use crate::animation::pose::Pose;
use crate::animation::stride::Walker;

/// How far the tail turns from the body's way at the stroke's widest (radians).
const BEAT: f32 = 0.55;
/// How many waves lie along the trunk at once.
const WAVES: f32 = 0.8;

/// Bends `body`'s trunk as it swims.
pub(in crate::animation) fn swim(pose: &mut Pose, body: &Body, walker: &Walker) {
    let bones = &body.coils;
    let count = bones.len().max(1) as f32;
    // Each bone's heading from the way, growing as the square of how far
    // back it is; a bone's own turn is its heading less the one in front's.
    let heading = |k: usize| {
        let along = k as f32 / count;
        BEAT * along * along * (TAU * (walker.phase - WAVES * along)).sin() * walker.moving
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
