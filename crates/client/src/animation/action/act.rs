//! An ability acted out as a layer, whichever kind: an activity (animation
//! plan PR 6), a shot (PR 4) or a melee move (PR 3), with how much of it shows.

use shared::ability::Ability;
use shared::creature::CreatureKind;

use super::activity::{Activity, acted};
use super::layer::Action;
use super::shooting::shooting;
use super::shot::shot_of;
use super::shot_timing::shot_moment;
use super::{choose, melee, moment};
use crate::animation::gait::Body;
use crate::common::Acting;
use crate::common::wield::Wield;

/// `acting` at `now` by this body holding these, and its weight; `None` when
/// it is over or has no move (spells are `casting`'s).
pub(in crate::animation) fn act(
    acting: &Acting,
    now: f32,
    held: &[Wield],
    body: &Body,
    kind: Option<CreatureKind>,
    joints: usize,
) -> Option<(Action, f32)> {
    if Activity::of_ability(acting.ability).is_some() {
        return acted(acting, now, body, joints);
    }
    if acting.ability == Ability::RangedAttack {
        let at = shot_moment(acting, now)?;
        let aimed = shot_of(held, body)?;
        return Some((shooting(aimed, &at, body, joints), at.weight));
    }
    let at = moment(acting, now)?;
    let chosen = choose(acting, held, body, kind)?;
    Some((melee(chosen, at.stroke + at.back, body, joints), at.weight))
}
