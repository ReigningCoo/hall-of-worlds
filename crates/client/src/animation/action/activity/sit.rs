//! Sitting on seats (animation plan PR 6; inn patrons "sit (stand)" until
//! now): anyone two-legged with arms standing still on a chair or bench sits,
//! thighs forwards level, shins down to the floor (or hanging when too short),
//! the body lowered onto the seat's top, forearms forwards as if on a table.

use bevy::prelude::*;
use shared::body::{Role, Side};
use shared::dungeon::Level;

use super::key::smooth;
use crate::animation::action::layer::Action;
use crate::animation::action::limb::{aim, fold, knee};
use crate::animation::action::melee::arm_on;
use crate::animation::gait::Body;
use crate::common::Rig;
use crate::common::seat::{SEAT_TOP_SHARE, is_seat};
use crate::dungeon_map::CELL_SIZE;
use crate::view3d::{MODEL_SCALE, TOKEN_HALF_THICKNESS};

/// Seconds to sit down or stand up.
const SETTLE: f32 = 0.5;
/// Walking eased below this counts as standing still.
const STILL: f32 = 0.1;
/// The hip joint's height over what it sits on, as a share of the leg.
const HIP_OVER_SEAT: f32 = 0.12;
/// How far back the hips sit from the token's middle, as a share of the
/// thigh, so the knees come over the seat's front.
const BACK: f32 = 0.3;

/// How far a model has sat down (on its anchor), 0 standing to 1 seated.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::animation) struct Sitting(pub f32);

impl Sitting {
    /// Eased towards seated while `still` and `on_seat`, else standing.
    pub fn settle(&mut self, on_seat: bool, moving: f32, seconds: f32) {
        let goal = if on_seat && moving < STILL { 1.0 } else { 0.0 };
        let step = seconds / SETTLE;
        self.0 = match goal > self.0 {
            true => (self.0 + step).min(goal),
            false => (self.0 - step).max(goal),
        };
    }

    /// How much of the seated pose shows.
    pub fn weight(self) -> f32 {
        smooth(self.0)
    }
}

/// Whether there is a seat at `(x, y)`.
pub(in crate::animation) fn on_seat(level: &Level, (x, y): (i64, i64)) -> bool {
    level
        .furniture_at(x, y)
        .is_some_and(|piece| is_seat(piece.furniture))
}

/// A seat's top over the top of the token's base, in the model's millimetres.
fn seat_mm() -> f32 {
    (CELL_SIZE * SEAT_TOP_SHARE - 2.0 * TOKEN_HALF_THICKNESS) / MODEL_SCALE
}

/// A bone's length, in millimetres.
fn length(rig: &Rig, at: usize) -> f32 {
    let joint = &rig.joints[at];
    (joint.to - joint.from).length()
}

/// The seated pose, for a body that sits: two hanging legs and arms.
pub(in crate::animation) fn seated(body: &Body, rig: &Rig, joints: usize) -> Option<Action> {
    let legs: Vec<_> = (body.legs.iter())
        .filter(|leg| leg.role == Role::Leg && !leg.upper)
        .collect();
    if legs.len() != 2 || body.arms.is_empty() || body.upper_trunk.is_some() {
        return None;
    }
    let mut action = Action::new(joints, 0);
    let mut lift = Vec3::ZERO;
    for leg in legs {
        let thigh = length(rig, leg.joints[0]);
        let shin = leg.joints.get(1).map_or(0.0, |&at| length(rig, at));
        // From the ankle to the ground, as it stands.
        let foot = (leg.reach - thigh - shin).max(0.0);
        let hip = seat_mm() + HIP_OVER_SEAT * leg.reach;
        // The shin slants forwards to reach the floor, or hangs when short.
        let slant = ((hip - foot) / shin.max(1.0)).clamp(-1.0, 1.0).acos();
        action.set(
            leg.joints[0],
            aim(leg.side, std::f32::consts::FRAC_PI_2, 0.0),
        );
        let bend = std::f32::consts::FRAC_PI_2 - slant;
        if let Some(&at) = leg.joints.get(1) {
            action.set(at, knee(bend));
        }
        if let Some(&at) = leg.joints.get(2) {
            action.set(at, Quat::from_rotation_x(slant));
        }
        lift = Vec3::new(0.0, hip - leg.reach, -BACK * thigh);
    }
    action.lift = lift;
    for side in [Side::Left, Side::Right] {
        if let Some(arm) = arm_on(body, side) {
            action.set(arm.joints[0], aim(side, 0.55, 0.1));
            if let Some(&elbow) = arm.joints.get(1) {
                action.set(elbow, fold(1.05));
            }
        }
    }
    Some(action)
}
