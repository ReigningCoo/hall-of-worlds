//! A shake when a critical hit lands (combat feedback plan PR 2): the struck
//! creature's trunk jitters, twisting and leaning, and lifts a little, dying
//! away fast. Laid over the flinch; never under Reduce Motion (`apply.rs`).

use std::f32::consts::PI;

use bevy::prelude::*;

use super::layer::Action;
use super::limb::trunk;
use super::melee::trunk_of;
use crate::animation::gait::Body;
use crate::view3d::TokenFlash;

/// How long a shake takes, in seconds.
const SHAKE: f32 = 0.3;

/// How far the trunk twists and leans at the start, in radians.
const TWIST: f32 = 0.14;
const LEAN: f32 = 0.09;

/// How fast it jitters, in radians a second.
const TWIST_RATE: f32 = 57.0;
const LEAN_RATE: f32 = 73.0;

/// How high it lifts at most, as a share of the legs' reach.
const LIFT: f32 = 0.04;

/// On a token's owner: when a critical hit last shook it, by the app's clock.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(in crate::animation) struct Shaking(pub f32);

/// Starts a shake on whoever has begun to flash for a critical hit. The flash
/// changes every frame it lasts, so one only starts once the last is well
/// under way.
pub(in crate::animation) fn notice_shakes(
    mut commands: Commands,
    time: Res<Time>,
    flashing: Query<(Entity, &TokenFlash, Option<&Shaking>), Changed<TokenFlash>>,
) {
    let now = time.elapsed_secs();
    for (owner, flash, shaking) in &flashing {
        if flash.is_critical() && shaking.is_none_or(|since| now - since.0 > 0.15) {
            commands.entity(owner).try_insert(Shaking(now));
        }
    }
}

/// The shake `since` seconds after it began, at full weight; `None` once
/// over.
pub(in crate::animation) fn shake_pose(
    body: &Body,
    joints: usize,
    since: f32,
) -> Option<(Action, f32)> {
    if !(0.0..SHAKE).contains(&since) {
        return None;
    }
    let share = since / SHAKE;
    let left = (1.0 - share) * (1.0 - share);
    let twist = TWIST * left * (since * TWIST_RATE).sin();
    let lean = LEAN * left * (since * LEAN_RATE + 1.0).sin();
    let mut action = Action::new(joints, trunk_of(body));
    action.trunk = trunk(shared::body::Side::Left, twist, lean);
    action.lift = Vec3::Z * LIFT * body.reach * (share * PI).sin();
    Some((action, 1.0))
}

#[cfg(test)]
mod tests;
