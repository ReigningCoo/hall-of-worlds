//! How much each joint moves each point of a model (skinning weights), worked out
//! from the point's place alone: the bone nearest it, shared with any other bone
//! nearly as near, so a limb bends smoothly at its joints. As a pure function of the
//! place, corners of flat-faced pieces in the same place always move alike and the
//! model never cracks however it is posed. Worn pieces' bodies and skirts leave out
//! the forearms and hands (`body_at`), and so do the dressed body's own trunk, legs
//! and head, so a hem by the hands stays put when they move and no skin shows
//! through it.

use std::cell::RefCell;

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::body::{Layout, Role};

use super::bones::distance_to;
use crate::common::Rig;
use crate::common::rig::{JointRole, RigJoint, WingBone};
use crate::item_art::body::WingShare;
use crate::item_art::hand::Grips;

mod flesh;
mod hands;
mod hips;
mod line;
pub(super) mod shell;
mod shoulders;

use flesh::Flesh;
use hands::Hands;
use hips::Hips;
use line::Line;
use shell::Shell;
use shoulders::Shoulders;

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
    /// A four-legged animal's, whose points go by how far they are outside it.
    flesh: Option<Flesh>,
    /// A snake's bones in a row, whose points go by how far along it they are.
    line: Option<Line>,
    /// A long body's trunk, bending in a row between its legs (`Rig::winds`).
    trunk: Option<Line>,
    /// An insect's or its like, whose shell never bends with its legs.
    shell: Option<Shell>,
    /// A people's, which bend there more smoothly.
    hips: Option<Hips>,
    /// A people's on two legs, which its body goes with but not the arms below them.
    shoulders: Option<Shoulders>,
    /// A people's, each moving as one piece from its wrist.
    hands: Option<Hands>,
    /// What was worked out already: a model's pieces, outline and skin share most of
    /// their places.
    known: RefCell<HashMap<(Among, [u32; 3]), Weights>>,
}

/// Which joints a point may move with.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Among {
    /// All but folded wings'.
    Body,
    /// Nor the forearms' and hands'.
    NoForearms,
    /// Only the trunk's, neck's, head's and arms': no legs, which hang beside the hands.
    Arms,
}

impl Among {
    fn may(self, joint: &RigJoint) -> bool {
        // A bird's feathers and a bat's wings say themselves which bones they move with (`wing`).
        if matches!(joint.role, JointRole::Feathered(_)) {
            return false;
        }
        let forearm = is_arm_joint(joint) && joint.bone > 0;
        match self {
            Among::Body => true,
            Among::NoForearms => !forearm,
            Among::Arms => !matches!(joint.role, JointRole::Limb(role) if !is_arm(role)),
        }
    }
}

fn is_arm(role: Role) -> bool {
    matches!(role, Role::Arm | Role::WingArm)
}

fn is_arm_joint(joint: &RigJoint) -> bool {
    matches!(joint.role, JointRole::Limb(role) if is_arm(role))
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
            flesh: None,
            line: None,
            trunk: None,
            shell: None,
            hips: None,
            shoulders: None,
            hands: None,
            known: RefCell::default(),
        }
    }

    /// The same for this body, by an animal's flesh rather than its bones alone, and
    /// with a people's hips
    /// and its hands, held in these grips.
    pub(super) fn of(rig: &'a Rig, layout: &Layout, grips: Grips) -> Self {
        let hips = Hips::of(rig, layout);
        Self {
            flesh: Flesh::of(layout),
            line: Line::of(rig, layout),
            trunk: Line::trunk(rig),
            shell: Shell::of(rig, layout),
            shoulders: hips.as_ref().and_then(|_| Shoulders::of(rig)),
            hips,
            hands: Hands::of(rig, layout, grips),
            ..Self::new(rig)
        }
    }

    /// The joints a point here moves with, never a folded wing's.
    pub(super) fn at(&self, at: Vec3) -> Weights {
        self.among(at, Among::Body)
    }

    /// The same for a point of a dressed body's trunk, legs or head, or of what is
    /// worn on them: never the forearms or hands (an arm's bones past the upper
    /// arm), which hang beside the hips, so a hem there stays put when they move.
    /// The upper arms still share the shoulders, so the seam there stays closed; a
    /// people's only by their shoulder end, as the elbow hangs beside the waist.
    pub(super) fn body_at(&self, at: Vec3) -> Weights {
        self.among(at, Among::NoForearms)
    }

    /// The same for the arms' own skin and what is worn on them: never the legs.
    pub(super) fn arms_at(&self, at: Vec3) -> Weights {
        self.among(at, Among::Arms)
    }

    /// The body part most of a point of the arms moves with.
    pub(super) fn arm_part(&self, at: Vec3) -> u32 {
        let (joints, shares) = self.arms_at(at);
        let most = (0..MOST).max_by(|&a, &b| shares[a].total_cmp(&shares[b]));
        self.rig.joints[usize::from(joints[most.unwrap_or(0)])].part
    }

    /// The joints a point of a wing moves with.
    pub(super) fn on_wing(&self, share: &WingShare) -> Weights {
        let joint = |bone: Option<WingBone>| {
            let of = |joint: &RigJoint| match bone {
                Some(bone) => {
                    joint.role == JointRole::Feathered(bone)
                        && (joint.side, joint.nth) == (Some(share.side), share.pair)
                }
                None => joint.role == JointRole::Trunk,
            };
            self.rig.joints.iter().position(of).unwrap_or(0) as u16
        };
        let joints = [joint(share.from), joint(Some(share.to)), 0, 0];
        (joints, [1.0 - share.share, share.share, 0.0, 0.0])
    }

    /// The joints among these that a point here moves with.
    fn among(&self, at: Vec3, among: Among) -> Weights {
        let key = (among, at.to_array().map(f32::to_bits));
        *(self.known.borrow_mut().entry(key)).or_insert_with(|| self.weigh(at, among))
    }

    fn weigh(&self, at: Vec3, among: Among) -> Weights {
        if let Some(line) = &self.line {
            return line.at(at);
        }
        if let Some(shell) = &self.shell {
            let upper = self.rig.joints.iter().filter(|joint| joint.upper);
            let other = upper.map(|joint| distance_to(at, joint.from, joint.to));
            if let Some(weights) = shell.at(at, other.fold(f32::MAX, f32::min)) {
                return weights;
            }
        }
        let shoulders = (self.shoulders.as_ref()).filter(|_| among == Among::NoForearms);
        let bare = |joint: &RigJoint| match among.may(joint) {
            true if shoulders.is_some() && is_arm_joint(joint) => {
                distance_to(at, joint.from, Shoulders::end(joint))
            }
            true => distance_to(at, joint.from, joint.to),
            false => f32::MAX,
        };
        let flesh = self.flesh.as_ref().filter(|_| {
            // Not for what is on or by a taur's upper body.
            let taur = self.rig.joints.iter().any(|joint| joint.upper);
            !taur
                || (self.rig.joints.iter())
                    .min_by(|a, b| bare(a).total_cmp(&bare(b)))
                    .is_some_and(|nearest| !nearest.upper)
        });
        let distance = |joint: &RigJoint| match flesh {
            Some(flesh) if among.may(joint) && !joint.upper => flesh.outside(at, joint),
            _ => bare(joint),
        };
        let told = |at: usize| {
            // A long trunk's first bone stands for all of them, until it is known how much
            // of the point is the trunk's.
            let row = self.trunk.is_some() && at > 0;
            self.shell.as_ref().is_some_and(|shell| shell.has(at))
                || row && self.rig.joints[at].role == JointRole::Trunk
        };
        let distances: Vec<f32> = (self.rig.joints.iter().enumerate())
            .map(|(at, joint)| if told(at) { f32::MAX } else { distance(joint) })
            .collect();
        let nearest = distances.iter().copied().fold(f32::MAX, f32::min);
        // Each bone nearly as near as the nearest shares it, less the further it is;
        // the largest kept, the earlier joint first when equal, so ties go the same
        // way every time.
        let mut kept = [(0_usize, 0.0_f32); MOST];
        for (joint, distance) in distances.into_iter().enumerate() {
            let past = ((distance - nearest) / self.band).min(1.0);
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
        if let Some(trunk) = &self.trunk {
            return along_trunk(weights, trunk.at(at));
        }
        let weights = match &self.hands {
            Some(hands) if among == Among::Arms => hands.bent(at, weights),
            _ => match shoulders {
                Some(shoulders) => shoulders.lowered(at, self.rig, weights),
                None => weights,
            },
        };
        match &self.hips {
            Some(hips) => hips.bent(at, weights),
            None => weights,
        }
    }
}

/// Weights with the share of the first bone (the trunk's) given to the two of its row this
/// point is by, in place of the least other.
fn along_trunk((mut joints, mut shares): Weights, (row, by): Weights) -> Weights {
    let Some(slot) = (0..MOST).find(|&at| joints[at] == 0 && shares[at] > 0.0) else {
        return (joints, shares);
    };
    let whole = shares[slot];
    (joints[slot], shares[slot]) = (row[0], whole * by[0]);
    if by[1] > 0.0 {
        let least = (0..MOST).filter(|&at| at != slot);
        let least = least.min_by(|&a, &b| shares[a].total_cmp(&shares[b]));
        let least = least.unwrap_or(MOST - 1);
        shares[slot] += shares[least];
        (joints[least], shares[least]) = (row[1], whole * by[1]);
    }
    (joints, shares)
}

/// A point moving only with this joint (what is held, slung or hung).
pub(super) fn rigid(joint: usize) -> Weights {
    ([joint as u16, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
}

#[cfg(test)]
mod tests;
