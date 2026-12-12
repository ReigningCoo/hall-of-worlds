//! Where an action is at a moment: how much of it is laid over walking
//! (`weight`), how far it has struck from wound back to struck through
//! (`stroke`) and how far it has been drawn back after (`back`).

use crate::common::Acting;

/// Seconds from wound back to struck through, as the ability lands.
pub(in crate::animation) const STRIKE: f32 = 0.15;
/// The shortest wind-up and recovery shown, in seconds, however quick.
const WIND: f32 = 0.12;
const RECOVER: f32 = 0.3;
/// Seconds a punch or kick takes to be drawn back after striking.
pub(in crate::animation) const PULL: f32 = 0.15;
/// Seconds an action called off takes to ease out.
const CALLED_OFF: f32 = 0.2;

/// An action's state at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::animation) struct Moment {
    /// How much of the action shows over walking, 0 to 1.
    pub weight: f32,
    /// From wound back (0) to struck through (1).
    pub stroke: f32,
    /// From struck through (0) to drawn back (1), after striking.
    pub back: f32,
    /// Seconds since it began.
    pub since: f32,
}

/// Eased from 0 to 1 as `share` goes from 0 to 1.
fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Where `acting` is at `now`, `None` once it is over (or not begun).
pub(in crate::animation) fn moment(acting: &Acting, now: f32) -> Option<Moment> {
    let since = now - acting.started;
    if since < 0.0 {
        return None;
    }
    let lands = acting.started + (acting.lands - acting.started).max(WIND);
    let into = smooth(since / (lands - acting.started));
    // Called off before it landed: eased out from then, never struck.
    if acting.ready < acting.lands {
        let out = 1.0 - smooth((now - acting.ready) / CALLED_OFF);
        return (out > 0.0).then_some(Moment {
            weight: into.min(out),
            stroke: 0.0,
            back: 0.0,
            since,
        });
    }
    let struck = lands + STRIKE;
    let end = acting.ready.max(struck + RECOVER);
    if now >= end {
        return None;
    }
    let out = 1.0 - smooth((now - struck) / (end - struck));
    Some(Moment {
        weight: into.min(out),
        stroke: smooth((now - lands) / STRIKE),
        back: smooth((now - struck) / PULL),
        since,
    })
}

#[cfg(test)]
mod tests;
