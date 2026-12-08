//! Where a shot is at a moment (animation plan PR 4): drawn or wound through
//! the wind-up the server timed, loosed as it lands, reloaded (a crossbow
//! spanned) until they can shoot again, and only then lowered, unless the
//! next shot follows straight on (`Acting::chained`).

use crate::common::Acting;

/// Seconds the moment of loosing takes, from aimed to followed through.
pub(in crate::animation) const LOOSE: f32 = 0.2;
/// Seconds to raise the weapon at first, and to lower it after.
const RAISE: f32 = 0.25;
const LOWER: f32 = 0.4;
/// Seconds a shot called off takes to be lowered.
const CALLED_OFF: f32 = 0.25;

/// Where in a shot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::animation) enum Stage {
    /// Through the wind-up, 0 to 1.
    Draw(f32),
    /// Loosing, 0 to 1 over `LOOSE`.
    Loose(f32),
    /// Reloading (spanning), 0 to 1 until they can shoot again.
    Reload(f32),
}

/// A shot's state at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::animation) struct ShotMoment {
    /// How much of it shows over walking, 0 to 1.
    pub weight: f32,
    pub stage: Stage,
    /// Seconds since it began, for whirling and spanning's cycles.
    pub since: f32,
}

fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// Where the shot `acting` is at `now`, `None` once it is over (or not begun).
pub(in crate::animation) fn shot_moment(acting: &Acting, now: f32) -> Option<ShotMoment> {
    let since = now - acting.started;
    if since < 0.0 {
        return None;
    }
    let wind = (acting.lands - acting.started).max(0.05);
    let raised = if acting.chained {
        1.0
    } else {
        smooth(since / RAISE)
    };
    let drawn = |at: f32| Stage::Draw(((at - acting.started) / wind).clamp(0.0, 1.0));
    // Called off before it was loosed: lowered from then, never loosed.
    if acting.ready < acting.lands {
        let out = 1.0 - smooth((now - acting.ready) / CALLED_OFF);
        return (out > 0.0).then_some(ShotMoment {
            weight: raised.min(out),
            stage: drawn(now.min(acting.ready)),
            since,
        });
    }
    let loosed = acting.lands + LOOSE;
    let (stage, out) = if now < acting.lands {
        (drawn(now), 1.0)
    } else if now < loosed {
        (Stage::Loose((now - acting.lands) / LOOSE), 1.0)
    } else if now < acting.ready {
        let share = (now - loosed) / (acting.ready - loosed);
        (Stage::Reload(share), 1.0)
    } else {
        let lowered = 1.0 - smooth((now - acting.ready.max(loosed)) / LOWER);
        (Stage::Reload(1.0), lowered)
    };
    (out > 0.0).then_some(ShotMoment {
        weight: raised.min(out),
        stage,
        since,
    })
}

#[cfg(test)]
mod tests;
