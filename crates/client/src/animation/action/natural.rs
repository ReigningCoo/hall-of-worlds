//! Moves made without arms: a kick, a beast's bite (any blow with the head) and
//! its claws (a foreleg raised and raked down). Angles in radians.

use bevy::prelude::*;
use shared::body::{Role, Side};

use super::chosen::{Chosen, Move};
use super::layer::Action;
use super::limb::{aim, fold, knee, trunk};
use super::melee::trunk_of;
use crate::animation::gait::Body;
use crate::animation::gait::body::Chain;

fn between(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

/// The first leg of these roles on this side, under the body (not a taur's
/// upper body), else on the other side.
fn leg_on<'a>(body: &'a Body, side: Side, roles: &[Role]) -> Option<&'a Chain> {
    let fits = |leg: &&Chain| roles.contains(&leg.role) && !leg.upper && leg.nth == 0;
    (body.legs.iter().filter(fits))
        .find(|leg| leg.side == side)
        .or_else(|| body.legs.iter().find(fits))
}

pub(super) fn natural(chosen: Chosen, stroke: f32, body: &Body, joints: usize) -> Action {
    let mut action = Action::new(joints, trunk_of(body));
    let reach = body.reach;
    match chosen.moves {
        Move::Kick => {
            let roles = [Role::Leg, Role::Hindleg, Role::Foreleg];
            if let Some(leg) = leg_on(body, chosen.side, &roles) {
                action.set(
                    leg.joints[0],
                    aim(leg.side, between(0.7, 1.35, stroke), 0.0),
                );
                if let Some(&bend) = leg.joints.get(1) {
                    action.set(bend, knee(between(1.5, 0.1, stroke)));
                }
            }
            action.trunk = trunk(chosen.side, 0.0, between(-0.1, -0.2, stroke));
        }
        Move::Claw => {
            let roles = [Role::Foreleg, Role::JointedLeg];
            if let Some(leg) = leg_on(body, chosen.side, &roles) {
                action.set(leg.joints[0], aim(leg.side, between(1.3, 0.4, stroke), 0.0));
                if let Some(&bend) = leg.joints.get(1) {
                    action.set(bend, fold(between(0.9, 0.1, stroke)));
                }
            }
            action.trunk = trunk(chosen.side, 0.0, between(-0.15, 0.15, stroke));
            action.lift = Vec3::Z * between(-0.05, 0.12, stroke) * reach;
        }
        // A bite, and every other blow with the head.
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
