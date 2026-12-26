//! Melee moves as poses: each written for the arm that makes it, wound back as
//! it lands and struck through after (`Moment::stroke`), the other arm helping
//! with a two-handed weapon or kept up as a guard. Angles in radians.

use shared::body::{Role, Side};

use super::chosen::{Chosen, Move};
use super::layer::Action;
use bevy::prelude::Quat;

use super::limb::{aim, fold, sign, trunk};
use super::natural;
use crate::animation::gait::Body;
use crate::animation::gait::body::Chain;

/// An arm's place in a move: raised (`pitch`), swung out to its side (`out`,
/// across the body when negative), and the elbow's bend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Arm {
    pub pitch: f32,
    pub out: f32,
    pub elbow: f32,
}

/// A move's two ends for the arm making it and the body: wound back, struck
/// through. `twist` brings the arm's shoulder forwards, `lean` the trunk
/// forwards, `reach` moves the body forwards by a share of the legs' length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct End {
    pub arm: Arm,
    pub twist: f32,
    pub lean: f32,
    pub reach: f32,
}

const fn end(pitch: f32, out: f32, elbow: f32, (twist, lean, reach): (f32, f32, f32)) -> End {
    End {
        arm: Arm { pitch, out, elbow },
        twist,
        lean,
        reach,
    }
}

/// Each arm move's wound back and struck through.
fn ends(moves: Move) -> Option<(End, End)> {
    Some(match moves {
        Move::Slash => (
            end(2.4, 1.2, 1.1, (-0.45, -0.05, 0.0)),
            end(1.25, -0.7, 0.15, (0.4, 0.12, 0.08)),
        ),
        Move::Thrust => (
            end(1.0, 0.35, 1.9, (-0.35, 0.0, 0.0)),
            end(1.55, -0.05, 0.05, (0.35, 0.15, 0.12)),
        ),
        Move::Overhead => (
            end(2.9, 0.15, 1.3, (-0.15, -0.12, 0.0)),
            end(0.95, -0.1, 0.1, (0.15, 0.3, 0.08)),
        ),
        Move::Punch => (
            end(0.9, 0.2, 2.2, (-0.3, 0.0, 0.0)),
            end(1.55, -0.15, 0.0, (0.4, 0.1, 0.08)),
        ),
        // The shield held before the chest, the elbow out (its forearm laid
        // across by `place_arm`; `elbow` unused).
        Move::Guard => (
            end(0.9, 0.35, 0.0, (0.15, 0.05, 0.0)),
            end(0.9, 0.35, 0.0, (0.15, 0.05, 0.0)),
        ),
        Move::Bash => (
            end(0.5, 0.3, 0.0, (-0.3, 0.0, 0.0)),
            end(1.3, 0.2, 0.0, (0.3, 0.2, 0.15)),
        ),
        Move::Kick | Move::Bite | Move::Claw | Move::Sting => return None,
    })
}

/// Where a punch is drawn back to after striking: the fist back up before
/// the face, ready again.
const PULLED: End = end(1.15, -0.1, 1.9, (0.05, 0.03, 0.02));

/// Between two numbers.
fn between(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

/// The arm on this side (a taur's upper body's), the first of several.
pub(super) fn arm_on(body: &Body, side: Side) -> Option<&Chain> {
    (body.arms.iter()).find(|arm| arm.side == side && arm.role == Role::Arm && arm.nth == 0)
}

/// A shield arm's forearm, from hanging: turned this far towards the other
/// side, so it lies across the chest a little raised, the shield on it facing
/// forwards (a hanging hand's shield faces forwards; folding the elbow alone
/// would tip it face up).
const ACROSS: f32 = 1.75;

/// Puts an arm in place; a shield arm (`across`) with its forearm across the
/// body whatever the upper arm does.
fn place_arm(action: &mut Action, chain: &Chain, arm: Arm, across: bool) {
    let upper = aim(chain.side, arm.pitch, arm.out);
    action.set(chain.joints[0], upper);
    if let Some(&elbow) = chain.joints.get(1) {
        let forearm = match across {
            true => upper.inverse() * Quat::from_rotation_z(-ACROSS * sign(chain.side)),
            false => fold(arm.elbow),
        };
        action.set(elbow, forearm);
    }
}

/// The trunk a move turns: a taur's upper one, else the root.
pub(super) fn trunk_of(body: &Body) -> usize {
    body.upper_trunk.unwrap_or(0)
}

/// The pose of `chosen` at `stroke` (0 wound back, 1 struck through, 2 drawn
/// back after: only punches and kicks are), for a body whose rig has `joints`
/// joints.
pub(in crate::animation) fn melee(
    chosen: Chosen,
    stroke: f32,
    body: &Body,
    joints: usize,
) -> Action {
    let mut action = Action::new(joints, trunk_of(body));
    let Some((wound, struck)) = ends(chosen.moves) else {
        return natural::natural(chosen, stroke, body, joints);
    };
    // Past struck through, a punch is drawn back; other moves stay struck.
    let (wound, struck, stroke) = match (stroke > 1.0, chosen.moves) {
        (true, Move::Punch) => (struck, PULLED, (stroke - 1.0).min(1.0)),
        _ => (wound, struck, stroke.min(1.0)),
    };
    let arm = Arm {
        pitch: between(wound.arm.pitch, struck.arm.pitch, stroke),
        out: between(wound.arm.out, struck.arm.out, stroke),
        elbow: between(wound.arm.elbow, struck.arm.elbow, stroke),
    };
    let twist = between(wound.twist, struck.twist, stroke);
    let lean = between(wound.lean, struck.lean, stroke);
    let reach = between(wound.reach, struck.reach, stroke);
    action.trunk = trunk(chosen.side, twist, lean);
    action.lift = bevy::prelude::Vec3::Z * reach * body.reach;
    let across = matches!(chosen.moves, Move::Guard | Move::Bash);
    if let Some(chain) = arm_on(body, chosen.side) {
        place_arm(&mut action, chain, arm, across);
    }
    let other = match chosen.side {
        Side::Left => Side::Right,
        _ => Side::Left,
    };
    let Some(chain) = arm_on(body, other) else {
        return action;
    };
    if chosen.both {
        // Both hands on the grip, the other arm reaching across to it.
        let helping = Arm {
            pitch: arm.pitch,
            out: -arm.out * 0.9 - 0.35,
            elbow: arm.elbow + 0.4,
        };
        place_arm(&mut action, chain, helping, false);
    } else if chosen.moves == Move::Punch {
        place_arm(
            &mut action,
            chain,
            Arm {
                pitch: 1.1,
                out: -0.3,
                elbow: 2.0,
            },
            false,
        );
    }
    action
}

#[cfg(test)]
mod tests;
