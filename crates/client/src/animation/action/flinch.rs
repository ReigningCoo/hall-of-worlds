//! A flinch when harmed: the trunk and head jerked back for a moment, as the
//! token flashes (`view3d::TokenFlash`).

use bevy::prelude::*;

use super::layer::Action;
use super::limb::trunk;
use super::melee::trunk_of;
use crate::animation::gait::Body;
use crate::view3d::TokenFlash;

/// How long a flinch takes, in seconds.
const FLINCH: f32 = 0.35;

/// On a token's owner: when it last flinched, by the app's clock.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(in crate::animation) struct Flinching(pub f32);

/// Starts a flinch on whoever has begun to flash. The flash changes every
/// frame it lasts, so one only starts once the last is well under way.
pub(in crate::animation) fn notice_flinches(
    mut commands: Commands,
    time: Res<Time>,
    flashing: Query<(Entity, Option<&Flinching>), Changed<TokenFlash>>,
) {
    let now = time.elapsed_secs();
    for (owner, flinching) in &flashing {
        if flinching.is_none_or(|since| now - since.0 > 0.15) {
            commands.entity(owner).try_insert(Flinching(now));
        }
    }
}

/// The flinch `since` seconds after it began, and how much of it shows; `None`
/// once over.
pub(in crate::animation) fn flinch_pose(
    body: &Body,
    joints: usize,
    since: f32,
) -> Option<(Action, f32)> {
    if !(0.0..FLINCH).contains(&since) {
        return None;
    }
    let mut action = Action::new(joints, trunk_of(body));
    action.trunk = trunk(shared::body::Side::Left, 0.0, -0.25);
    for &at in body.necks.iter().chain(&body.heads) {
        action.set(at, Quat::from_rotation_x(-0.2));
    }
    Some((action, (since / FLINCH * std::f32::consts::PI).sin()))
}
