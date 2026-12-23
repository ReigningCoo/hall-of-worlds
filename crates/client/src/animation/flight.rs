//! Flying (`common::Flies`, `shared::flight`): a flyer rises above the ground, high
//! to travel and low to fight, and beats its wings (a bat's folded
//! ones, wing-arms, and a bird's opened from their folds, `wings`) while it is up;
//! landed, it settles back and folds them.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::Role;
use shared::flight::Flight;

use super::pose::Pose;
use crate::common::Rig;
use crate::common::rig::JointRole;

mod wings;

/// How high a flyer flies, in the model's millimetres (first guesses).
pub(super) const HIGH: f32 = 1500.0;
const LOW: f32 = 500.0;

/// How quickly it rises or settles: the share of the way left gone a second.
const EASE: f32 = 3.0;

/// Wing beats a second; slower under Reduce Motion.
const BEATS: f32 = 4.0;
const STILL_BEATS: f32 = 1.5;

/// The height it is going to now.
fn height(flight: Option<Flight>) -> f32 {
    match flight {
        Some(Flight::High) => HIGH,
        Some(Flight::Low) => LOW,
        Some(Flight::Landed) | None => 0.0,
    }
}

/// Eases `aloft` (its height now) towards how high it flies, lifts the pose by it
/// and beats the wings while it is up.
pub(super) fn fly(pose: &mut Pose, rig: &Rig, flight: Option<Flight>, aloft: &mut f32, at: Beat) {
    let wanted = height(flight);
    *aloft += (wanted - *aloft) * (1.0 - (-EASE * at.seconds).exp());
    if *aloft < 1.0 {
        *aloft = aloft.max(0.0);
        return;
    }
    pose.lift.y += *aloft;
    let up = (*aloft / LOW).min(1.0);
    let beats = if at.still { STILL_BEATS } else { BEATS };
    let beat = (at.now * beats * TAU + at.seed).sin();
    let Some(along) = spine(rig) else {
        return;
    };
    for (index, joint) in rig.joints.iter().enumerate() {
        let sign = match joint.side {
            Some(shared::body::Side::Left) => -1.0,
            _ => 1.0,
        };
        let angle = match joint.role {
            JointRole::Wing => 0.6 + 0.6 * beat,
            JointRole::Limb(Role::WingArm) if joint.bone == 0 => 1.4 + 0.5 * beat,
            _ => continue,
        };
        pose.turn_about(index, along, angle * up * sign);
    }
    if wings::has_any(rig) {
        wings::open(pose, rig, up, at.now * beats * TAU + at.seed);
    }
}

/// The frame's clock for a beat: seconds since the last, the time, its own offset
/// and Reduce Motion.
#[derive(Clone, Copy)]
pub(super) struct Beat {
    pub seconds: f32,
    pub now: f32,
    pub seed: f32,
    pub still: bool,
}

/// The way along the spine, hips to neck, turned flat across (about which wings lift).
fn spine(rig: &Rig) -> Option<Vec3> {
    let trunk = rig.joints.first()?;
    let way = trunk.to - trunk.from;
    Vec3::new(0.0, way.y, way.z).try_normalize()
}

#[cfg(test)]
mod tests;
