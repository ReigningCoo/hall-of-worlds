//! A sting at the end of a trailing tail (a wyvern's): the tail is whipped up over the
//! back, the head ducks under it, and the barb is driven down in front. Angles in radians.

use bevy::prelude::*;

use super::layer::Action;
use super::natural::between;
use crate::animation::gait::Body;

/// How far each of the tail's bones turns up on the one before, wound back and struck.
const RAISED: [f32; 3] = [1.15, 0.95, 1.15];
const STRUCK: [f32; 3] = [1.85, 0.95, 0.5];
/// How far the neck goes down out of its way.
const DUCKS: f32 = 0.35;

/// `stroke` from 0 (wound back) to 1 (struck through).
pub(super) fn sting(action: &mut Action, body: &Body, stroke: f32) {
    for (nth, &at) in body.tail.iter().enumerate() {
        let nth = nth.min(RAISED.len() - 1);
        let up = between(RAISED[nth], STRUCK[nth], stroke);
        action.set(at, Quat::from_rotation_x(up));
    }
    let down = between(DUCKS * 0.5, DUCKS, stroke);
    for &at in &body.necks {
        action.set(at, Quat::from_rotation_x(down));
    }
    for &at in &body.heads {
        action.set(at, Quat::from_rotation_x(-down));
    }
    action.lift = Vec3::Z * between(-0.1, 0.35, stroke) * body.reach;
}

#[cfg(test)]
mod tests;
