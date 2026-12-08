//! A shot as a pose (animation plan PR 4): its keys (`shot_keys`) followed
//! through the stages the server timed (`shot_timing`), whirled or spanned in
//! cycles, the main hand keeping what it holds pointing straight ahead.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::Side;

use super::layer::Action;
use super::limb::{aim, fold, sign, trunk};
use super::melee::{arm_on, trunk_of};
use super::shot::Aimed;
use super::shot_keys::{Arm, Key, Keys, between, keys};
use super::shot_timing::{ShotMoment, Stage};
use crate::animation::gait::Body;
use crate::animation::gait::body::Chain;

/// Whirls a second over the head, and spanning strokes a second.
const WHIRLS: f32 = 2.0;
const STROKES: f32 = 0.8;

fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Where the keys are at this stage, before any cycle.
fn keyed(keys: &Keys, stage: Stage) -> Key {
    match stage {
        Stage::Draw(share) => between(&keys.ready, &keys.aimed, smooth(share / keys.aim_at)),
        Stage::Loose(share) => between(&keys.aimed, &keys.loosed, smooth(share)),
        Stage::Reload(share) => match keys.fetch {
            Some(fetch) if share < 0.5 => between(&keys.loosed, &fetch, smooth(share * 2.0)),
            Some(fetch) => between(&fetch, &keys.ready, smooth(share * 2.0 - 1.0)),
            None => between(&keys.loosed, &keys.ready, smooth(share)),
        },
    }
}

/// How far in a cycle is laid on: whirling once aimed until loosed, spanning
/// through the middle of reloading, fading in and out.
fn cycling(keys: &Keys, stage: Stage) -> f32 {
    match stage {
        Stage::Draw(share) if keys.whirl => smooth((share - keys.aim_at * 0.5) / keys.aim_at),
        Stage::Reload(share) if keys.span => {
            smooth((share - 0.15) / 0.15).min(smooth((0.85 - share) / 0.15))
        }
        _ => 0.0,
    }
}

/// Puts an arm in place, its hand turned so what it holds points straight
/// ahead of the body (turned `trunk`), at `level` from how it hangs at rest.
fn place(action: &mut Action, chain: &Chain, arm: Arm, level: Option<f32>, trunk: Quat) {
    let roll = Quat::from_rotation_y(arm.roll * sign(chain.side));
    let upper = aim(chain.side, arm.pitch, arm.out) * roll;
    let forearm = fold(arm.elbow);
    action.set(chain.joints[0], upper);
    if let Some(&elbow) = chain.joints.get(1) {
        action.set(elbow, forearm);
    }
    if let (Some(level), Some(&hand)) = (level, chain.joints.get(2)) {
        let wanted = Quat::from_rotation_x(level);
        action.set(
            hand,
            ((trunk * upper * forearm).inverse() * wanted).normalize(),
        );
    }
}

/// The pose of `aimed` at `moment`, for a body whose rig has `joints` joints.
pub(in crate::animation) fn shooting(
    aimed: Aimed,
    moment: &ShotMoment,
    body: &Body,
    joints: usize,
) -> Action {
    let keys = keys(aimed.shot);
    let mut key = keyed(&keys, moment.stage);
    let cycle = cycling(&keys, moment.stage);
    if cycle > 0.0 {
        if keys.whirl {
            let turn = moment.since * WHIRLS * TAU;
            key.main.out += 0.6 * cycle * turn.sin();
            key.main.pitch += 0.25 * cycle * turn.cos();
        } else {
            let stroke = (moment.since * STROKES * TAU).sin();
            key.main.elbow += 0.5 * cycle * stroke;
            key.other.elbow -= 0.5 * cycle * stroke;
            key.main.pitch += 0.2 * cycle * stroke;
        }
    }
    let mut action = Action::new(joints, trunk_of(body));
    let turned = trunk(aimed.side, key.twist, key.lean);
    action.trunk = turned;
    action.lift = Vec3::Z * key.reach * body.reach;
    if let Some(chain) = arm_on(body, aimed.side) {
        place(&mut action, chain, key.main, keys.level, turned);
    }
    let other = match aimed.side {
        Side::Left => Side::Right,
        _ => Side::Left,
    };
    if let Some(chain) = arm_on(body, other) {
        place(&mut action, chain, key.other, None, turned);
    }
    action
}

#[cfg(test)]
mod tests;
