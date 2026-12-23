//! How a people's wrists bend: a hand moves as one piece with whatever it holds, and the
//! skin goes over to it smoothly across the wrist. By the nearest bone alone, a hand
//! turned up round a bow, or its thumb, would go partly with the forearm.

use bevy::prelude::*;
use shared::armour::hands::Hand;
use shared::body::{Layout, Role};

use super::{Weights, is_arm};
use crate::common::Rig;
use crate::common::rig::JointRole;
use crate::item_art::hand::{Axes, Grips};

/// How far either side of the wrist it bends, as a share of the hand's length.
const BAND: f32 = 0.09;

struct Wrist {
    forearm: u16,
    hand: u16,
    at: Vec3,
    /// The way across it, between the forearm's and the hand's.
    way: Vec3,
    band: f32,
}

pub(super) struct Hands(Vec<Wrist>);

impl Hands {
    pub(super) fn of(rig: &Rig, layout: &Layout, grips: Grips) -> Option<Self> {
        let upper = layout.upper_body();
        let body = upper.as_ref().unwrap_or(layout);
        let arms = body.limbs().filter(|limb| limb.role == Role::Arm);
        let wrists: Vec<Wrist> = arms
            .filter_map(|arm| {
                let hand = Hand::of_arm(body, arm)?;
                let axes = Axes::gripping(&hand, grips.on(arm.side));
                let joint = |bone: usize| {
                    (rig.joints.iter()).position(|joint| {
                        matches!(joint.role, JointRole::Limb(role) if is_arm(role))
                            && joint.upper == upper.is_some()
                            && joint.bone == bone
                            && (joint.from.x > 0.0) == (axes.wrist.x > 0.0)
                    })
                };
                let (forearm, hand_joint) = (joint(1)?, joint(2)?);
                let bone = &rig.joints[hand_joint];
                let along = (bone.from - rig.joints[forearm].from).normalize_or(Vec3::NEG_Y);
                Some(Wrist {
                    forearm: forearm as u16,
                    hand: hand_joint as u16,
                    at: bone.from,
                    way: (along + axes.down).normalize_or(along),
                    band: bone.from.distance(bone.to) * BAND,
                })
            })
            .collect();
        (!wrists.is_empty()).then_some(Self(wrists))
    }

    /// The weights of a point of an arm, with what the forearm and hand have of it
    /// shared out again by which side of the wrist it is.
    pub(super) fn bent(&self, at: Vec3, (joints, mut shares): Weights) -> Weights {
        let heaviest = (0..shares.len()).max_by(|&a, &b| shares[a].total_cmp(&shares[b]));
        let nearest = joints[heaviest.unwrap_or(0)];
        let ours = |wrist: &&Wrist| nearest == wrist.forearm || nearest == wrist.hand;
        let Some(wrist) = self.0.iter().find(ours) else {
            return (joints, shares);
        };
        let past = ((at - wrist.at).dot(wrist.way) / wrist.band * 0.5 + 0.5).clamp(0.0, 1.0);
        let past = past * past * (3.0 - 2.0 * past);
        if past <= 0.0 && !joints.contains(&wrist.hand) {
            return (joints, shares);
        }
        // The upper arm's share, by the elbow, stays.
        let mut joints = joints;
        let mass: f32 = (joints.iter().zip(&shares))
            .filter(|(joint, _)| [wrist.forearm, wrist.hand].contains(joint))
            .map(|(_, share)| share)
            .sum();
        let mut left = [
            (wrist.forearm, mass * (1.0 - past)),
            (wrist.hand, mass * past),
        ]
        .into_iter();
        for slot in 0..joints.len() {
            let free = shares[slot] <= 0.0 || [wrist.forearm, wrist.hand].contains(&joints[slot]);
            if free {
                (joints[slot], shares[slot]) = left.next().unwrap_or((0, 0.0));
            }
        }
        (joints, shares)
    }
}
