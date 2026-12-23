//! How a people's hips bend: flesh, clothes and all above a hip joint stays with the
//! trunk, and what is a little below it goes over to the thigh smoothly. By the nearest
//! bone alone the sides of the hips, nearer the thigh's top than the spine, would swing
//! back as someone sits down, out through what they wear.

use bevy::prelude::*;
use shared::body::{Layout, Role};

use super::{MOST, Weights};
use crate::common::Rig;
use crate::common::rig::JointRole;
use crate::item_art::body::is_person;

/// How far below its hip a thigh moves all by itself, as a share of its length.
const BELOW: f32 = 0.3;

pub(super) struct Hips {
    trunk: u16,
    /// Each thigh's joint, its hip's height, where it moves by itself, and how
    /// far across it is.
    thighs: Vec<(u16, f32, f32, f32)>,
}

impl Hips {
    /// `None` for whoever isn't a people on two legs.
    pub(super) fn of(rig: &Rig, layout: &Layout) -> Option<Self> {
        if !is_person(layout) || layout.upper.is_some() {
            return None;
        }
        let trunk = (rig.joints.iter()).position(|joint| joint.role == JointRole::Trunk)?;
        let thighs = (rig.joints.iter().enumerate())
            .filter(|(_, joint)| joint.role == JointRole::Limb(Role::Leg) && joint.bone == 0)
            .map(|(at, joint)| {
                let long = (joint.to - joint.from).length();
                (
                    at as u16,
                    joint.from.y,
                    joint.from.y - long * BELOW,
                    joint.from.x,
                )
            })
            .collect();
        Some(Self {
            trunk: trunk as u16,
            thighs,
        })
    }

    /// The weights of a point at `at`, with what the trunk and thighs have of it shared
    /// out again by its height alone, so skin and what lies over it bend alike.
    pub(super) fn bent(&self, at: Vec3, weights: Weights) -> Weights {
        let ours =
            |joint: u16| joint == self.trunk || self.thighs.iter().any(|thigh| thigh.0 == joint);
        let (joints, shares) = weights;
        let given = || joints.into_iter().zip(shares);
        let mass: f32 = given()
            .filter(|given| ours(given.0))
            .map(|given| given.1)
            .sum();
        let Some(&(_, hip, own, _)) = self.thighs.first().filter(|_| mass > 0.0) else {
            return weights;
        };
        let down = (hip - at.y) / (hip - own);
        if down >= 1.0 {
            return weights;
        }
        let down = down.max(0.0);
        let bends = mass * down * down * (3.0 - 2.0 * down);
        let mut all: Vec<(u16, f32)> = given().filter(|given| !ours(given.0)).collect();
        all.push((self.trunk, mass - bends));
        for &(joint, ..) in &self.thighs {
            let was: f32 = given()
                .filter(|given| given.0 == joint)
                .map(|given| given.1)
                .sum();
            all.push((joint, bends * self.side(joint, at.x).lerp(was / mass, down)));
        }
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all.resize(MOST, (0, 0.0));
        let total: f32 = all.iter().map(|given| given.1).sum();
        (
            std::array::from_fn(|slot| all[slot].0),
            std::array::from_fn(|slot| all[slot].1 / total),
        )
    }

    /// How much of what is this far across goes with this thigh and not the other: all
    /// of it beyond the thigh's own top, half in the middle.
    fn side(&self, joint: u16, x: f32) -> f32 {
        let across = (self.thighs.iter())
            .find(|thigh| thigh.0 == joint)
            .map_or(1.0, |thigh| thigh.3);
        (0.5 + x / across * 0.5).clamp(0.0, 1.0)
    }
}
