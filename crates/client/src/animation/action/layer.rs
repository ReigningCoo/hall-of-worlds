//! An action as a layer over the walking pose: turns for the joints it takes
//! (arms, a leg, the neck), a turn of the trunk, and the body moved.

use bevy::prelude::*;

use crate::animation::pose::Pose;
use crate::common::Rig;
use crate::common::rig::JointRole;

/// Turns for the joints an action takes, in place of walking's; the trunk's
/// turn on top of walking's (the legs and tail kept as they were); and how
/// far the body moves, in the model's millimetres.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::animation) struct Action {
    pub turns: Vec<Option<Quat>>,
    /// The trunk it turns: the root, or a taur's upper trunk.
    pub trunk_at: usize,
    pub trunk: Quat,
    pub lift: Vec3,
}

impl Action {
    pub fn new(joints: usize, trunk_at: usize) -> Self {
        Self {
            turns: vec![None; joints],
            trunk_at,
            trunk: Quat::IDENTITY,
            lift: Vec3::ZERO,
        }
    }

    /// Takes a joint, turned so.
    pub fn set(&mut self, at: usize, turn: Quat) {
        if let Some(slot) = self.turns.get_mut(at) {
            *slot = Some(turn);
        }
    }

    /// Lays it over `pose` by `weight` (0 none of it, 1 all).
    pub fn over(&self, pose: &mut Pose, rig: &Rig, weight: f32) {
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            return;
        }
        let turn = Quat::IDENTITY.slerp(self.trunk, weight);
        if let Some(old) = pose.turns.get(self.trunk_at).copied() {
            let new = (turn * old).normalize();
            pose.turns[self.trunk_at] = new;
            // The root carries the legs and tail: they stay as walking had them.
            if rig.joints[self.trunk_at].parent.is_none() {
                let undo = new.inverse() * old;
                for (at, joint) in rig.joints.iter().enumerate() {
                    if joint.parent == Some(self.trunk_at) && stays(joint.role) {
                        pose.turns[at] = (undo * pose.turns[at]).normalize();
                    }
                }
            }
        }
        for (at, wanted) in self.turns.iter().enumerate() {
            if let (Some(wanted), Some(turn)) = (wanted, pose.turns.get_mut(at)) {
                *turn = turn.slerp(*wanted, weight).normalize();
            }
        }
        pose.lift += self.lift * weight;
    }
}

/// Whether a joint on the root keeps its own way when the trunk turns: legs
/// and the tail do, arms, neck and an upper trunk go with it.
fn stays(role: JointRole) -> bool {
    use shared::body::Role;
    match role {
        JointRole::Tail => true,
        JointRole::Limb(role) => !matches!(role, Role::Arm | Role::WingArm),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
