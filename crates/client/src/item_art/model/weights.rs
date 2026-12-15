//! How much each joint moves each point of a model (skinning weights), worked out
//! from the point's place alone: the bone nearest it, shared with any other bone
//! nearly as near, so a limb bends smoothly at its joints. As a pure function of the
//! place, corners of flat-faced pieces in the same place always move alike and the
//! model never cracks however it is posed. Worn pieces' bodies and skirts leave out
//! the forearms and hands (`body_at`), and so do the dressed body's own trunk, legs
//! and head, so a hem by the hands stays put when they move and no skin shows
//! through it.

use bevy::prelude::*;
use shared::body::Role;

use super::bones::distance_to;
use crate::common::Rig;
use crate::common::rig::{JointRole, RigJoint};

/// The most joints a point moves with (Bevy's four).
const MOST: usize = 4;

/// How far past the nearest bone another still shares a point, as a share of the
/// model's size (the span of its joints).
const BAND_SHARE: f32 = 0.03;

/// Joint indices and weights for one point, as Bevy's `ATTRIBUTE_JOINT_INDEX` and
/// `ATTRIBUTE_JOINT_WEIGHT` take them; the weights add up to one.
pub(super) type Weights = ([u16; MOST], [f32; MOST]);

/// What a model's points are weighed by: its rig and the band.
pub(super) struct Weigher<'a> {
    rig: &'a Rig,
    band: f32,
}

impl<'a> Weigher<'a> {
    pub(super) fn new(rig: &'a Rig) -> Self {
        let [low, high] = (rig.joints.iter())
            .flat_map(|joint| [joint.from, joint.to])
            .fold([Vec3::MAX, Vec3::MIN], |[low, high], at| {
                [low.min(at), high.max(at)]
            });
        let span = (high - low).length();
        Self {
            rig,
            band: (span * BAND_SHARE).max(1.0),
        }
    }

    /// The joints a point here moves with, never a folded wing's.
    pub(super) fn at(&self, at: Vec3) -> Weights {
        self.among(at, |joint| joint.role != JointRole::Wing)
    }

    /// The same for feathers, which folded wings move too.
    pub(super) fn feathers_at(&self, at: Vec3) -> Weights {
        self.among(at, |_| true)
    }

    /// The same for a point of a dressed body's trunk, legs or head, or of what is
    /// worn on them: never the forearms or hands (an arm's bones past the upper
    /// arm), which hang beside the hips, so a hem there stays put when they move.
    /// The upper arms still share the shoulders, so the seam there stays closed.
    pub(super) fn body_at(&self, at: Vec3) -> Weights {
        self.among(at, |joint| {
            joint.role != JointRole::Wing
                && !(matches!(joint.role, JointRole::Limb(Role::Arm | Role::WingArm))
                    && joint.bone > 0)
        })
    }

    /// The joints among those `may` allows that a point here moves with.
    fn among(&self, at: Vec3, may: impl Fn(&RigJoint) -> bool) -> Weights {
        let distance = |joint: &RigJoint| match may(joint) {
            true => distance_to(at, joint.from, joint.to),
            false => f32::MAX,
        };
        let nearest = (self.rig.joints.iter())
            .map(distance)
            .fold(f32::MAX, f32::min);
        // Each bone nearly as near as the nearest shares it, less the further it is;
        // the largest kept, the earlier joint first when equal, so ties go the same
        // way every time.
        let mut kept = [(0_usize, 0.0_f32); MOST];
        for (joint, bone) in self.rig.joints.iter().enumerate() {
            let past = ((distance(bone) - nearest) / self.band).min(1.0);
            let share = (1.0 - past) * (1.0 - past);
            if share <= 0.0 {
                continue;
            }
            if let Some(slot) = kept.iter().position(|(_, kept)| share > *kept) {
                kept.copy_within(slot..MOST - 1, slot + 1);
                kept[slot] = (joint, share);
            }
        }
        let total: f32 = kept.iter().map(|(_, share)| share).sum();
        let mut weights: Weights = ([0; MOST], [0.0; MOST]);
        for (slot, (joint, share)) in kept.into_iter().enumerate() {
            weights.0[slot] = joint as u16;
            weights.1[slot] = share / total;
        }
        weights
    }
}

/// A point moving only with this joint (what is held, slung or hung).
pub(super) fn rigid(joint: usize) -> Weights {
    ([joint as u16, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
}

#[cfg(test)]
mod tests;
