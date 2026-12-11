//! The crouch both sneaking (`sneak`) and activities (`action::activity`)
//! bend two legs into: each thigh raised from hanging, the knee bent twice as
//! far and the foot kept flat, so the foot stays under the hip as the body is
//! lowered.

use bevy::prelude::*;
use shared::body::Side;

use crate::animation::action::limb::{aim, knee};

/// A crouching leg's turns, hip to foot, for a thigh raised `angle` from
/// hanging; `raise` is what the hip itself turns (the angle, plus whatever the
/// trunk above it leans, when the hip turns with the trunk).
pub(in crate::animation) fn crouched_leg(side: Side, angle: f32, raise: f32) -> [Quat; 3] {
    [
        aim(side, raise, 0.0),
        knee(2.0 * angle),
        Quat::from_rotation_x(-angle),
    ]
}

/// How far a leg of `reach` (hip to foot) crouching by `angle` lowers the body.
pub(in crate::animation) fn crouch_drop(reach: f32, angle: f32) -> f32 {
    reach * (1.0 - angle.cos())
}
