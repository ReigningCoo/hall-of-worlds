//! A long body on four legs (`Rig::winds`, a dragon's of the eastern form): its trunk
//! bends from side to side between its legs in a wave running back along it as it walks,
//! and it stands in the bends it stopped in, a little deeper.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::body::Body;
use crate::animation::pose::Pose;
use crate::animation::stride::Walker;

/// How far the trunk turns from its way at the wave's widest (radians), going and
/// standing; how many waves lie along it.
const GOING: f32 = 0.2;
const STANDING: f32 = 0.27;
const WAVES: f32 = 0.95;

/// On top of its walk: each of the trunk's bones, straight again at the hips so its hind
/// feet go straight on.
pub(super) fn wind(pose: &mut Pose, body: &Body, walker: &Walker) {
    let count = body.coils.len().max(1) as f32;
    let bend = STANDING + (GOING - STANDING) * walker.moving;
    let heading = |k: usize| {
        let along = k as f32 / count;
        // Straight at both ends.
        let grown = (along * TAU / 2.0).sin().max(0.0).sqrt();
        bend * grown * (TAU * (walker.phase - WAVES * along) + walker.seed).sin()
    };
    let mut before = 0.0;
    for (k, &bone) in body.coils.iter().enumerate() {
        let now = heading(k + 1);
        pose.turn(bone, Quat::from_rotation_y(now - before));
        before = now;
    }
}
