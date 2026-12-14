//! Which part of the body each point of a model is on: the bone it is nearest, the
//! trunk, neck, head or a limb's bone (for markings and a hit's flash; skinning
//! weighs points by `weights.rs`).

use bevy::prelude::*;
use shared::body::{Layout, MAX_BONES, MAX_LIMBS};

use super::rig::rig_of;
use crate::common::rig::JointRole;

/// A part of the body, as a number on each vertex (`common::ATTRIBUTE_BODY_PART`): `TRUNK`, `NECK`, `HEAD`, then each
/// limb's bones in turn (`limb`), and the same again past `UPPER` for a taur's upper
/// body. A tail's bones (`tail`) are only the rig's: points are never tagged with them.
pub struct BodyPart;

// The tail's bones fit below a taur's upper body.
const _: () = assert!(BodyPart::TAIL + 4 <= BodyPart::UPPER);

impl BodyPart {
    pub const TRUNK: u32 = 0;
    pub const NECK: u32 = 1;
    pub const HEAD: u32 = 2;
    /// A tail's first bone, after every limb's.
    pub const TAIL: u32 = (3 + MAX_LIMBS * MAX_BONES) as u32;
    /// Added for a taur's upper body: past the lower body's tail, and low
    /// enough that a person's parts above it stay within the 128 a hit's flash
    /// marks (`common::FlashArea`).
    pub const UPPER: u32 = 96;

    /// Bone `bone` (from where it hangs) of the limb in slot `slot` of its layout.
    pub fn limb(slot: usize, bone: usize) -> u32 {
        (3 + slot * MAX_BONES + bone) as u32
    }

    /// Bone `bone` of the tail, from its root.
    pub fn tail(bone: usize) -> u32 {
        Self::TAIL + bone as u32
    }
}

/// A body's bones as lines between points, in millimetres.
pub(in crate::item_art) struct Bones(Vec<(u32, Vec3, Vec3)>);

impl Bones {
    /// The bones of this body, and of a taur's upper body: the rig's, but the tail's.
    pub(in crate::item_art) fn of(layout: &Layout) -> Self {
        let rig = rig_of(layout);
        Self(
            (rig.joints.iter())
                .filter(|joint| joint.role != JointRole::Tail)
                .map(|joint| (joint.part, joint.from, joint.to))
                .collect(),
        )
    }

    /// The part a point moves with: the bone nearest it.
    pub(in crate::item_art) fn part_at(&self, at: Vec3) -> u32 {
        let distance = |(_, from, to): &(u32, Vec3, Vec3)| distance_to(at, *from, *to);
        self.0
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .map_or(BodyPart::TRUNK, |bone| bone.0)
    }
}

/// How far a point is from the bone between these.
pub(super) fn distance_to(at: Vec3, from: Vec3, to: Vec3) -> f32 {
    let along = to - from;
    let share = (at - from).dot(along) / along.length_squared().max(1.0);
    at.distance(from + along * share.clamp(0.0, 1.0))
}
