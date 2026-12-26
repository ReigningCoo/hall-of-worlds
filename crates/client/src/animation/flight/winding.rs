//! A long body with no wings in the air (`Rig::winds`, a dragon's of the eastern form): it
//! swims through it, a wave running back along its trunk and tail from side to side, with
//! a lower one up and down.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::Pose;
use crate::common::Rig;
use crate::common::rig::JointRole;

/// How far it bends to each side at its widest, and up and down, in radians.
const ASIDE: f32 = 0.62;
const OVER: f32 = 0.3;
/// How many waves lie along it at once, and how many pass a second; under Reduce Motion.
const WAVES: f32 = 1.25;
const A_SECOND: f32 = 0.4;
const STILL: f32 = 0.15;
/// How far back along it the wave has come to its widest.
const WIDEST: f32 = 0.35;

pub(super) fn wind(pose: &mut Pose, rig: &Rig, ease: f32, (now, seed, still): (f32, f32, bool)) {
    let passing = now * if still { STILL } else { A_SECOND } + seed / TAU;
    let row = |joint: &crate::common::rig::RigJoint| match joint.role {
        JointRole::Trunk => joint.bone > 0 && !joint.upper,
        JointRole::Tail => true,
        _ => false,
    };
    let bones: Vec<usize> = (0..rig.joints.len())
        .filter(|&at| row(&rig.joints[at]))
        .collect();
    let count = bones.len().max(1) as f32;
    // Each bone's heading from the way; its own turn is its heading less the one in
    // front's.
    let heading = |k: usize| {
        let along = k as f32 / count;
        let grows = (along / WIDEST).min(1.0);
        let wave = TAU * (passing - WAVES * along);
        let (aside, over) = (ASIDE * wave.sin(), OVER * (wave * 0.5 + 1.0).sin());
        Quat::from_rotation_y(aside * grows) * Quat::from_rotation_x(over * grows)
    };
    let mut before = Quat::IDENTITY;
    for (k, &bone) in bones.iter().enumerate() {
        let now = heading(k + 1);
        pose.turns[bone] = pose.turns[bone].slerp(before.inverse() * now, ease);
        before = now;
    }
}

#[cfg(test)]
mod tests;
