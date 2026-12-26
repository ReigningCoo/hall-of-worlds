//! Wings that are walked on (`Rig::wings_walked`, a wyvern's) kept folded: whichever way
//! the forelegs they hang from turn, their long fingers go on lying along the body's side.

use bevy::prelude::*;

use super::pose::Pose;
use crate::common::Rig;

/// How much of their arms' turning they are kept out of.
const STEADY: f32 = 0.85;

/// How much of a fall's flinging of the arms is left, so that a dead one's wings stay
/// folded: half open, the skin between them would show its wrong side.
const LIMP: f32 = 0.2;

/// Holds the wings folded on a body that falls dead.
pub(super) fn hold(pose: &mut Pose, rig: &Rig) {
    if !rig.wings_walked {
        return;
    }
    for (at, turn) in pose.turns.iter_mut().enumerate() {
        if rig.wing_bone(at).is_some() && !rig.hangs_on_leg(at) {
            *turn = Quat::IDENTITY.slerp(*turn, LIMP);
        }
    }
    steady(pose, rig);
}

/// Turns the fingers back by as much as the bones they hang from have turned.
pub(super) fn steady(pose: &mut Pose, rig: &Rig) {
    if !rig.wings_walked {
        return;
    }
    let mut whole = vec![Quat::IDENTITY; rig.joints.len()];
    for at in 0..rig.joints.len() {
        if rig.wing_bone(at).is_none() {
            continue;
        }
        let on = rig.joints[at]
            .parent
            .map_or(Quat::IDENTITY, |parent| whole[parent]);
        if rig.hangs_on_leg(at) {
            pose.turns[at] = Quat::IDENTITY.slerp(on.inverse(), STEADY);
        }
        whole[at] = on * pose.turns[at];
    }
}

#[cfg(test)]
mod tests;
