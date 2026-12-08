//! When an activity shows and where its loop is: an ability's from when it
//! began until a little after it lands (an axe's blow falling as it lands),
//! the server's busy news for as long as it said, at least its row's `least`.

use super::key::smooth;
use super::pose::pose;
use super::table::row;
use super::{Activity, Doing};
use crate::animation::action::layer::Action;
use crate::animation::gait::Body;
use crate::common::Acting;

/// Seconds it takes to ease in and out.
const EASE_IN: f32 = 0.3;
const EASE_OUT: f32 = 0.35;
/// Seconds past landing a blow is followed through.
const FOLLOW: f32 = 0.25;

/// How much shows at `now` of something from `started` to `end`: `None`
/// before and once eased out. Already in when `chained` on from the last.
fn weight(started: f32, end: f32, now: f32, chained: bool) -> Option<f32> {
    if now < started {
        return None;
    }
    let into = if chained {
        1.0
    } else {
        smooth((now - started) / EASE_IN)
    };
    let out = 1.0 - smooth((now - end) / EASE_OUT);
    (out > 0.0).then_some(into.min(out))
}

/// An ability that is an activity, acted out at `now`, and its weight.
pub(in crate::animation) fn acted(
    acting: &Acting,
    now: f32,
    body: &Body,
    joints: usize,
) -> Option<(Action, f32)> {
    let activity = Activity::of_ability(acting.ability)?;
    let row = row(activity);
    // Called off before it landed: eased out from then.
    let end = match acting.ready < acting.lands {
        true => acting.ready,
        false => acting.ready.max(acting.lands + FOLLOW),
    };
    let weight = weight(acting.started, end, now, acting.chained)?;
    let phase = match row.strike {
        Some(strike) => (now - acting.lands) / row.period + strike,
        None => (now - acting.started) / row.period,
    };
    Some((pose(&row.at(phase), body, joints), weight))
}

/// What the server said someone is busy at, acted out at `now`.
pub(in crate::animation) fn doing(
    doing: &Doing,
    now: f32,
    body: &Body,
    joints: usize,
) -> Option<(Action, f32)> {
    let row = row(doing.activity);
    let end = doing.until.max(doing.started + row.least);
    let weight = weight(doing.started, end, now, false)?;
    let phase = (now - doing.started) / row.period;
    Some((pose(&row.at(phase), body, joints), weight))
}
