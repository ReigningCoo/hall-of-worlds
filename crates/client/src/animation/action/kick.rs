//! A kick, the same at creatures and doors: the knee drawn up high and bent
//! (chambered), then the hip driven forwards and the knee straightened so the
//! sole of the foot leads, the trunk leaning back against it, then the leg
//! drawn back. Angles in radians.

use bevy::prelude::*;
use shared::body::{Role, Side};

use super::layer::Action;
use super::limb::{aim, fold, knee, trunk};
use super::natural::{between, leg_on};
use crate::animation::gait::Body;

/// One key of the kick: the thigh raised from hanging, the knee's bend, the
/// foot flexed up towards the shin, the trunk's lean (back when negative) and
/// the hip moved forwards by a share of the legs' length.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Key {
    thigh: f32,
    knee: f32,
    foot: f32,
    lean: f32,
    hip: f32,
}

/// Knee high and bent, the foot under it.
const CHAMBER: Key = Key {
    thigh: 1.55,
    knee: 1.9,
    foot: 0.0,
    lean: -0.08,
    hip: 0.0,
};
/// Pushed through: the leg nearly straight ahead, the sole leading.
const PUSH: Key = Key {
    thigh: 1.3,
    knee: 0.1,
    foot: 0.45,
    lean: -0.28,
    hip: 0.1,
};
/// Drawn back after, on the way down.
const RECOVER: Key = Key {
    thigh: 1.1,
    knee: 1.4,
    foot: 0.1,
    lean: -0.1,
    hip: 0.02,
};

fn mix(from: Key, to: Key, share: f32) -> Key {
    Key {
        thigh: between(from.thigh, to.thigh, share),
        knee: between(from.knee, to.knee, share),
        foot: between(from.foot, to.foot, share),
        lean: between(from.lean, to.lean, share),
        hip: between(from.hip, to.hip, share),
    }
}

/// The key at `swing`: 0 chambered (as it lands), 1 pushed through, 2 drawn
/// back.
fn key_at(swing: f32) -> Key {
    match swing <= 1.0 {
        true => mix(CHAMBER, PUSH, swing.max(0.0)),
        false => mix(PUSH, RECOVER, (swing - 1.0).min(1.0)),
    }
}

/// Lays the kick at `swing` on `action` with the leg on `side`.
pub(super) fn kick(action: &mut Action, body: &Body, side: Side, swing: f32) {
    let key = key_at(swing);
    let roles = [Role::Leg, Role::Hindleg, Role::Foreleg];
    if let Some(leg) = leg_on(body, side, &roles) {
        action.set(leg.joints[0], aim(leg.side, key.thigh, 0.0));
        if let Some(&bend) = leg.joints.get(1) {
            action.set(bend, knee(key.knee));
        }
        if let Some(&foot) = leg.joints.get(2) {
            action.set(foot, fold(key.foot));
        }
    }
    action.trunk = trunk(side, 0.0, key.lean);
    action.lift = Vec3::Z * key.hip * body.reach;
}

#[cfg(test)]
mod tests;
