//! A pose: a turn for every joint of a model's rig, and how far the whole body is
//! raised or lowered. Layers of pose are worked out apart and blended (`mixed`), or
//! laid on top of each other (`turn`).

use bevy::prelude::*;

/// A turn for each joint of a rig (`common::Rig::joints`, in its order) from its rest
/// place, and an offset for the root (the trunk), in the model's millimetres.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pose {
    pub turns: Vec<Quat>,
    pub lift: Vec3,
}

impl Pose {
    /// Every joint at rest.
    pub fn rest(joints: usize) -> Self {
        Self {
            turns: vec![Quat::IDENTITY; joints],
            lift: Vec3::ZERO,
        }
    }

    /// Adds a turn to a joint, on top of what it has (in its own space).
    pub fn turn(&mut self, at: usize, by: Quat) {
        if let Some(turn) = self.turns.get_mut(at) {
            *turn = (*turn * by).normalize();
        }
    }

    /// Adds a turn of `angle` radians about `axis` (in the joint's own space).
    pub fn turn_about(&mut self, at: usize, axis: Vec3, angle: f32) {
        if angle != 0.0 {
            self.turn(at, Quat::from_axis_angle(axis, angle));
        }
    }

    /// This pose, `share` of the way to `other` (0 this one, 1 the other).
    pub fn mixed(&self, other: &Pose, share: f32) -> Pose {
        let share = share.clamp(0.0, 1.0);
        Pose {
            turns: (self.turns.iter().zip(&other.turns))
                .map(|(from, to)| from.slerp(*to, share))
                .collect(),
            lift: self.lift.lerp(other.lift, share),
        }
    }

    /// Another pose laid on top of this one: its turns after these, its lift added.
    pub fn and(mut self, other: &Pose) -> Pose {
        for (at, turn) in other.turns.iter().enumerate() {
            self.turn(at, *turn);
        }
        self.lift += other.lift;
        self
    }
}
