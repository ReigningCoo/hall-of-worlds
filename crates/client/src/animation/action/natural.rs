//! Moves made without arms: a kick, a wyvern's sting (`sting`), a beast's bite (any blow with the head) and
//! its claws (a foreleg raised and raked down). Angles in radians.

use bevy::prelude::*;
use shared::body::{Role, Side};

use super::chosen::{Chosen, Move};
use super::kick::kick;
use super::layer::Action;
use super::limb::{aim, fold, trunk};
use super::melee::trunk_of;
use super::sting::sting;
use crate::animation::gait::Body;
use crate::animation::gait::body::Chain;

pub(super) fn between(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

/// The first leg of these roles on this side, under the body (not a taur's
/// upper body), else on the other side.
pub(super) fn leg_on<'a>(body: &'a Body, side: Side, roles: &[Role]) -> Option<&'a Chain> {
    let fits = |leg: &&Chain| roles.contains(&leg.role) && !leg.upper && leg.nth == 0;
    (body.legs.iter().filter(fits))
        .find(|leg| leg.side == side)
        .or_else(|| body.legs.iter().find(fits))
}

/// Whether its claws are a scorpion's: no forelegs, only jointed ones.
fn has_pincers(body: &Body) -> bool {
    leg_on(body, Side::Left, &[Role::Foreleg]).is_none()
        && leg_on(body, Side::Left, &[Role::JointedLeg]).is_some()
}

/// `stroke` from 0 (wound back) to 1 (struck through); a kick also goes on to
/// 2 (drawn back after).
pub(super) fn natural(chosen: Chosen, stroke: f32, body: &Body, joints: usize) -> Action {
    let mut action = Action::new(joints, trunk_of(body));
    let (swing, stroke) = (stroke, stroke.min(1.0));
    let reach = body.reach;
    match chosen.moves {
        Move::Kick => kick(&mut action, body, chosen.side, swing),
        Move::Sting => sting(&mut action, body, stroke),
        // A scorpion's are the pincers on its head, struck with below.
        Move::Claw if !has_pincers(body) => {
            let roles = [Role::Foreleg];
            if let Some(leg) = leg_on(body, chosen.side, &roles) {
                action.set(leg.joints[0], aim(leg.side, between(1.3, 0.4, stroke), 0.0));
                if let Some(&bend) = leg.joints.get(1) {
                    action.set(bend, fold(between(0.9, 0.1, stroke)));
                }
            }
            action.trunk = trunk(chosen.side, 0.0, between(-0.15, 0.15, stroke));
            action.lift = Vec3::Z * between(-0.05, 0.12, stroke) * reach;
        }
        // A bite, a scorpion's pincers, and every other blow with the head.
        _ => {
            let neck = between(-0.3, 0.3, stroke);
            for &at in &body.necks {
                action.set(at, Quat::from_rotation_x(neck));
            }
            for &at in &body.heads {
                action.set(at, Quat::from_rotation_x(between(-0.25, 0.3, stroke)));
            }
            action.trunk = trunk(chosen.side, 0.0, between(-0.08, 0.1, stroke));
            action.lift = Vec3::Z * between(-0.05, 0.15, stroke) * reach;
        }
    }
    action
}
