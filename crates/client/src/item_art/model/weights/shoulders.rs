//! How much of a raised arm a people's body, and what is worn on that, goes with: the
//! shoulder, so the seam with the arm's own skin or sleeve stays closed, and less and
//! less below it. The elbow hangs beside the waist, so by the nearest bone alone the
//! waist, and a belt or trousers on it, would go up with it.

use bevy::prelude::*;

use super::{Weights, is_arm_joint};
use crate::common::Rig;
use crate::common::rig::{JointRole, RigJoint};

/// How much of the upper arm, from the shoulder, the body goes with.
const SHOULDER: f32 = 0.3;
/// How far down the upper arm the body goes over from it to the trunk: from below where
/// its skin and sleeves go on from the body's (0.65 at most) to above every people's
/// waist (a kobold's is the nearest, at 0.85).
const OVER: [f32; 2] = [0.65, 0.75];

pub(super) struct Shoulders {
    trunk: u16,
    /// How high the shoulders are, and how far below them the elbows.
    high: f32,
    long: f32,
}

impl Shoulders {
    /// `None` without arms; for a people on two legs.
    pub(super) fn of(rig: &Rig) -> Option<Self> {
        let trunk = (rig.joints.iter()).position(|joint| joint.role == JointRole::Trunk)?;
        let arm = (rig.joints.iter()).find(|joint| is_arm_joint(joint) && joint.bone == 0)?;
        Some(Self {
            trunk: trunk as u16,
            high: arm.from.y,
            long: arm.from.y - arm.to.y,
        })
    }

    /// Where the part of an upper arm the body goes with ends.
    pub(super) fn end(joint: &RigJoint) -> Vec3 {
        joint.from.lerp(joint.to, SHOULDER)
    }

    /// The weights of a point of the body at `at`, with what the arms have of it going
    /// over to the trunk below the shoulder.
    pub(super) fn lowered(&self, at: Vec3, rig: &Rig, weights: Weights) -> Weights {
        let down = (self.high - at.y) / self.long;
        let past = ((down - OVER[0]) / (OVER[1] - OVER[0])).clamp(0.0, 1.0);
        if past <= 0.0 {
            return weights;
        }
        let gone = past * past * (3.0 - 2.0 * past);
        let (mut joints, mut shares) = weights;
        let mut over = 0.0;
        for (joint, share) in joints.iter().zip(&mut shares) {
            if is_arm_joint(&rig.joints[usize::from(*joint)]) {
                over += *share * gone;
                *share *= 1.0 - gone;
            }
        }
        if over <= 0.0 {
            return weights;
        }
        // To the trunk's own place, or else one that is free, or the least.
        let own = (0..joints.len()).find(|&slot| joints[slot] == self.trunk && shares[slot] > 0.0);
        let least = (0..joints.len()).min_by(|&a, &b| shares[a].total_cmp(&shares[b]));
        let slot = own.or(least).unwrap_or(0);
        if own.is_none() {
            (joints[slot], shares[slot]) = (self.trunk, 0.0);
        }
        shares[slot] += over;
        let total: f32 = shares.iter().sum();
        (joints, shares.map(|share| share / total))
    }
}
