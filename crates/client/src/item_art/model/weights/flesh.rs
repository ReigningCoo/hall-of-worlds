//! How far a point of a four-legged animal is outside the flesh round each bone. Its
//! barrel is far thicker than its legs, so its belly is nearer a thigh's bone than its
//! spine: going by the bones alone, a leg swinging would drag the belly with it.

use bevy::prelude::*;
use shared::body::Layout;

use super::super::super::body::{TrunkSolid, trunk_solid};
use super::super::bones::{BodyPart, distance_to};
use crate::common::rig::{JointRole, RigJoint};

pub(super) struct Flesh {
    trunk: TrunkSolid,
    /// Each limb's bones by body part, with how thick they are at both ends.
    limbs: Vec<(u32, [f32; 2])>,
    neck: f32,
    head: f32,
}

impl Flesh {
    /// `None` for a body that isn't a four-legged animal's.
    pub(super) fn of(layout: &Layout) -> Option<Self> {
        let trunk = trunk_solid(layout)?;
        let mut limbs = Vec::new();
        for (slot, limb) in layout.limbs.iter().enumerate() {
            let bones = limb.iter().flat_map(|limb| limb.bones.iter().flatten());
            for (at, bone) in bones.enumerate() {
                let thick = [bone.radius as f32, bone.end_radius as f32];
                limbs.push((BodyPart::limb(slot, at), thick));
            }
        }
        let head = (layout.head.shape)
            .and_then(|shape| shape.rings.iter().map(|ring| ring.half).max())
            .unwrap_or(0);
        Some(Self {
            trunk,
            limbs,
            neck: layout.neck.radius as f32,
            head: head as f32,
        })
    }

    /// How far a point is outside the flesh round this bone, 0 inside it.
    pub(super) fn outside(&self, at: Vec3, joint: &RigJoint) -> f32 {
        let thick = match joint.role {
            JointRole::Trunk => return self.trunk.outside(at).max(0.0),
            JointRole::Neck => self.neck,
            JointRole::Head => self.head,
            _ => self.thick(at, joint),
        };
        (distance_to(at, joint.from, joint.to) - thick).max(0.0)
    }

    /// How thick a limb is where this point is along the bone; 0 for what isn't one.
    fn thick(&self, at: Vec3, joint: &RigJoint) -> f32 {
        let Some((_, [from, to])) = self.limbs.iter().find(|limb| limb.0 == joint.part) else {
            return 0.0;
        };
        let along = joint.to - joint.from;
        let share = (at - joint.from).dot(along) / along.length_squared().max(1.0);
        from + (to - from) * share.clamp(0.0, 1.0)
    }
}
