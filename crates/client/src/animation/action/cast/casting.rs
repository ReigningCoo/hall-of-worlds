//! A cast as a pose (animation plan PR 5): the key it is at (`timing`) put
//! into the arms (the right the main one), wrists, trunk and a stamping knee.
//! Arms, wrists and the trunk only: hands have no finger bones yet.

use bevy::prelude::*;
use shared::body::{Role, Side};

use super::super::layer::Action;
use super::super::limb::{aim, fold, knee, trunk};
use super::super::melee::{arm_on, trunk_of};
use super::key::Hand;
use super::spell_cast::SpellCast;
use super::timing::{key_at, weight};
use crate::animation::gait::Body;
use crate::animation::gait::body::Chain;

/// The pose of `cast` at `now` and its weight, its wind-up ending at `lands`
/// if known; `None` once over, or for a body with no arms.
pub(in crate::animation) fn casting(
    cast: &SpellCast,
    lands: Option<f32>,
    now: f32,
    body: &Body,
    joints: usize,
) -> Option<(Action, f32)> {
    let main = arm_on(body, Side::Right);
    let other = arm_on(body, Side::Left);
    if main.is_none() && other.is_none() {
        return None;
    }
    let times = cast.released();
    let weight = weight(cast, &times, lands, now)?;
    let key = key_at(cast, &times, cast.moves.len(), now);
    let mut action = Action::new(joints, trunk_of(body));
    action.trunk = trunk(Side::Right, key.twist, key.lean);
    action.lift = Vec3::Z * key.reach * body.reach;
    if let Some(chain) = main {
        place(&mut action, chain, key.main);
    }
    if let Some(chain) = other {
        place(&mut action, chain, key.other);
    }
    // A knee lifted to stamp, on a body standing on its own two legs.
    let leg = (body.legs.iter())
        .find(|leg| leg.role == Role::Leg && leg.side == Side::Right && !leg.upper && leg.nth == 0);
    if key.stamp > 0.0
        && body.upper_trunk.is_none()
        && let Some(leg) = leg
    {
        action.set(leg.joints[0], aim(Side::Right, 1.1 * key.stamp, 0.0));
        if let Some(&bend) = leg.joints.get(1) {
            action.set(bend, knee(1.5 * key.stamp));
        }
    }
    Some((action, weight))
}

/// Puts an arm in place: raised and swung out, the elbow and wrist bent.
fn place(action: &mut Action, chain: &Chain, hand: Hand) {
    action.set(chain.joints[0], aim(chain.side, hand.pitch, hand.out));
    if let Some(&elbow) = chain.joints.get(1) {
        action.set(elbow, fold(hand.elbow));
    }
    if let Some(&wrist) = chain.joints.get(2) {
        action.set(wrist, fold(hand.wrist));
    }
}
