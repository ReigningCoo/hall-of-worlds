//! Flying (`common::Flies`, `shared::flight`): a flyer rises above the ground, high
//! to travel and low to fight, and beats its wings (wing-arms, and a
//! bird's or a bat's opened from their folds, `wings`, a dragon's, `beside`) while it is
//! up; landed, it settles back and folds them. A long dragon with none winds through the
//! air (`winding`).

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::Role;
use shared::flight::Flight;

use super::pose::Pose;
use crate::common::Rig;
use crate::common::rig::JointRole;

mod beside;
mod heights;
mod winding;
pub(super) mod wings;

pub(super) use heights::Manner;
#[cfg(test)]
use heights::{HIGH, LOW};

/// Wing beats a second at most under Reduce Motion.
const STILL_BEATS: f32 = 1.5;

/// Eases `aloft` (its height now) towards how high it flies, lifts the pose by it
/// and beats the wings while it is up.
pub(super) fn fly(pose: &mut Pose, rig: &Rig, flight: Option<Flight>, aloft: &mut f32, at: Beat) {
    let manner = Manner::of(rig);
    let wanted = manner.height(flight);
    *aloft += (wanted - *aloft) * (1.0 - (-manner.ease * at.seconds).exp());
    if *aloft < 1.0 {
        *aloft = aloft.max(0.0);
        return;
    }
    pose.lift.y += *aloft;
    let up = (*aloft / manner.low).min(1.0);
    let beats = match at.still {
        true => manner.beats.min(STILL_BEATS),
        false => manner.beats,
    };
    let turn = at.now * beats * TAU + at.seed;
    if manner.large {
        let ease = beside::smooth(up);
        let over = (*aloft - manner.low) / (manner.high - manner.low);
        let strength = beside::strength(at.now, at.seed, over);
        beside::tuck(pose, rig, ease * at.free);
        beside::open(pose, rig, ease, (turn, strength));
        if rig.winds {
            winding::wind(pose, rig, ease, (at.now, at.seed, at.still));
        }
        return;
    }
    let beat = turn.sin();
    let Some(along) = spine(rig) else {
        return;
    };
    for (index, joint) in rig.joints.iter().enumerate() {
        let sign = match joint.side {
            Some(shared::body::Side::Left) => -1.0,
            _ => 1.0,
        };
        let angle = match joint.role {
            JointRole::Limb(Role::WingArm) if joint.bone == 0 => 1.4 + 0.5 * beat,
            _ => continue,
        };
        pose.turn_about(index, along, angle * up * sign);
    }
    if wings::has_any(rig) {
        wings::open(pose, rig, up, turn);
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
    /// How little its limbs are taken by anything it does, of 1.
    pub free: f32,
}

/// The way along the spine, hips to neck, turned flat across (about which wings lift).
fn spine(rig: &Rig) -> Option<Vec3> {
    let trunk = rig.joints.first()?;
    let way = trunk.to - trunk.from;
    Vec3::new(0.0, way.y, way.z).try_normalize()
}

#[cfg(test)]
mod tests;
