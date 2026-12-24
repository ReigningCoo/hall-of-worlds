//! A jointed leg's points go by how near they are to its own bones, a sting's by how far
//! along its tail they are, and jaws and feelers by being in front of the neck: all the
//! rest of a hard shell stays with the trunk, so no plate ever bends with a leg.

use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use shared::body::{Layout, Role};

use super::{MOST, Weights, rigid};
use crate::common::Rig;
use crate::common::rig::JointRole;
use crate::item_art::body::arthropods::{bow, head_from, is_arthropod, plates, tail_line};

/// How far from its bones a leg's points may be, in its thicknesses there: beside the body, and out
/// past it, where only its spines and claws are.
const BESIDE: f32 = 1.7;
const PAST: f32 = 3.2;
/// How far out from the middle, in the body's half widths, is past it.
const OUT: f32 = 1.25;
/// How much of a thigh passes from the body to the leg, and of any bone to the next.
const HIP: f32 = 0.22;
const JOINT: f32 = 0.05;
/// How far from its line a tail's points may be, in its thicknesses: along it, and by its
/// sting.
const TAIL: f32 = 1.7;
const STING: f32 = 3.6;

struct Bone {
    joint: usize,
    from: Vec3,
    to: Vec3,
    thick: f32,
    /// How far up its middle bows.
    bow: f32,
}

impl Bone {
    /// How far along it a point is, and how far from it.
    fn nearest(&self, at: Vec3) -> (f32, f32) {
        let along = self.to - self.from;
        let share = (at - self.from).dot(along) / along.length_squared().max(1.0);
        let share = share.clamp(0.0, 1.0);
        let bowed = Vec3::Y * self.bow * (1.0 - (2.0 * share - 1.0).powi(2));
        (share, at.distance(self.from + along * share + bowed))
    }
}

pub(in crate::item_art::model) struct Shell {
    legs: Vec<Vec<Bone>>,
    /// The corners of the plates that legs come out right beside, as by a beetle's wing
    /// cases: never a leg's, however near.
    plates: HashSet<IVec3>,
    /// A sting's line, its bones and how thick it is.
    tail: Option<(Vec<Vec3>, Vec<usize>, f32)>,
    trunk: usize,
    head: Option<(usize, f32, f32)>,
    past: f32,
    /// Whether any other limbs or body are left to weigh the rest by.
    others: bool,
}

impl Shell {
    pub(in crate::item_art::model) fn of(rig: &Rig, layout: &Layout) -> Option<Self> {
        if !is_arthropod(layout) {
            return None;
        }
        let joints = || {
            rig.joints
                .iter()
                .enumerate()
                .filter(|(_, joint)| !joint.upper)
        };
        let first = |role: JointRole| joints().find(|(_, joint)| joint.role == role);
        let hips = joints().filter(|(_, joint)| {
            joint.role == JointRole::Limb(Role::JointedLeg) && joint.bone == 0
        });
        let limbs = layout.limbs().filter(|limb| limb.role == Role::JointedLeg);
        let legs = (hips.zip(limbs))
            .map(|((hip, _), limb)| {
                (limb.bones.iter().flatten().enumerate())
                    .map(|(bone, shape)| {
                        let joint = &rig.joints[hip + bone];
                        Bone {
                            joint: hip + bone,
                            from: joint.from,
                            to: joint.to,
                            thick: shape.radius as f32,
                            bow: match bone {
                                0 => bow(layout) * joint.from.distance(joint.to),
                                _ => 0.0,
                            },
                        }
                    })
                    .collect()
            })
            .collect();
        let across = layout.spine.chest.half.0 as f32;
        let bones: Vec<usize> = (joints().filter(|(_, joint)| joint.role == JointRole::Tail))
            .map(|(at, _)| at)
            .collect();
        let line = tail_line(layout);
        Some(Shell {
            legs,
            plates: (plates(layout).iter().flatten().copied().map(corner)).collect(),
            tail: (!line.is_empty() && !bones.is_empty()).then_some((line, bones, across * 0.4)),
            trunk: first(JointRole::Trunk)?.0,
            head: first(JointRole::Head)
                .zip(head_from(layout))
                .map(|((joint, _), (from, over))| (joint, from, over)),
            past: across * OUT,
            others: rig.joints.iter().any(|joint| {
                joint.upper
                    || matches!(joint.role, JointRole::Limb(role) if role != Role::JointedLeg)
                    || matches!(joint.role, JointRole::Feathered(_))
            }),
        })
    }

    /// The joints a point moves with, if it is on what these tell of; else it goes by
    /// the bones near it, but a leg's or a sting's. `other` is how far it is from the
    /// nearest bone of a person standing on this body.
    pub(super) fn at(&self, at: Vec3, other: f32) -> Option<Weights> {
        if let Some(weights) = self.on_leg(at, other).or_else(|| self.on_tail(at)) {
            return Some(weights);
        }
        if self.others {
            return None;
        }
        Some(match self.head {
            Some((joint, from, over)) => {
                let share = smooth((at.z - from) / over);
                pair(self.trunk, joint, share)
            }
            None => rigid(self.trunk),
        })
    }

    /// Whether a joint is one whose points are told here.
    pub(in crate::item_art::model) fn has(&self, joint: usize) -> bool {
        (self.legs.iter().flatten()).any(|bone| bone.joint == joint)
            || (self.tail.as_ref()).is_some_and(|(_, bones, _)| bones.contains(&joint))
    }

    fn on_leg(&self, at: Vec3, other: f32) -> Option<Weights> {
        if self.plates.contains(&corner(at)) {
            return None;
        }
        let reach = if at.x.abs() > self.past { PAST } else { BESIDE };
        let (leg, bone, far) = (self.legs.iter())
            .flat_map(|leg| {
                leg.iter()
                    .enumerate()
                    .map(move |(at, bone)| (leg, at, bone))
            })
            .map(|(leg, place, bone)| (leg, place, bone.nearest(at).1 / bone.thick))
            .min_by(|(.., a), (.., b)| a.total_cmp(b))?;
        let near = &leg[bone];
        if far > reach || far * near.thick > other {
            return None;
        }
        let (share, _) = near.nearest(at);
        Some(match bone {
            0 if share < HIP => pair(self.trunk, near.joint, smooth(share / HIP)),
            1.. if share < JOINT => {
                pair(leg[bone - 1].joint, near.joint, 0.5 + 0.5 * share / JOINT)
            }
            _ if share > 1.0 - JOINT && bone + 1 < leg.len() => pair(
                near.joint,
                leg[bone + 1].joint,
                0.5 * (share - 1.0 + JOINT) / JOINT,
            ),
            _ => rigid(near.joint),
        })
    }

    fn on_tail(&self, at: Vec3) -> Option<Weights> {
        let (line, bones, thick) = self.tail.as_ref()?;
        let last = line.len() - 1;
        let (near, far) = (line.iter().enumerate())
            .map(|(place, on)| (place, on.distance(at)))
            .min_by(|(_, a), (_, b)| a.total_cmp(b))?;
        let share = near as f32 / last as f32;
        let reach = if share > 0.85 { STING } else { TAIL };
        if far > reach * thick {
            return None;
        }
        // The first of it is under the last plate of the back.
        if share < 0.1 {
            return Some(pair(self.trunk, bones[0], smooth(share / 0.1)));
        }
        let along = share * bones.len() as f32;
        let bone = (along as usize).min(bones.len() - 1);
        let into = along - bone as f32;
        Some(match () {
            _ if into < 0.2 && bone > 0 => pair(bones[bone - 1], bones[bone], 0.5 + into / 0.4),
            _ if into > 0.8 && bone + 1 < bones.len() => {
                pair(bones[bone], bones[bone + 1], (into - 0.8) / 0.4)
            }
            _ => rigid(bones[bone]),
        })
    }

    /// The joint most of a point moves with, if told here (`other` as in `at`).
    pub(in crate::item_art::model) fn joint_at(&self, at: Vec3, other: f32) -> Option<usize> {
        let (joints, shares) = self.at(at, other)?;
        let most = usize::from(shares[1] > shares[0]);
        Some(usize::from(joints[most]))
    }
}

/// A place to a quarter of a millimetre.
fn corner(at: Vec3) -> IVec3 {
    (at * 4.0).round().as_ivec3()
}

fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// A share of the second joint and the rest of the first.
fn pair(first: usize, second: usize, share: f32) -> Weights {
    let mut weights: Weights = ([0; MOST], [0.0; MOST]);
    weights.0[0] = first as u16;
    weights.1[0] = 1.0 - share;
    if share > 0.0 {
        weights.0[1] = second as u16;
        weights.1[1] = share;
    }
    weights
}

#[cfg(test)]
mod tests;
