//! Turning before travelling on the world map: a journey faces its first step
//! and waits there until the model has turned, then faces each step it takes,
//! by the step's own direction (not the smoothed movement, which a quick frame
//! can carry a long way).

use std::f64::consts::TAU;

use shared::facing::{Heading, TURN};

use crate::view3d::MODEL_TURN_SPEED;

/// The way from one world map point to another, if they differ.
pub(super) fn step_heading(from: (i64, i64), to: (i64, i64)) -> Option<Heading> {
    Heading::of(to.0 - from.0, to.1 - from.1)
}

/// How long to wait for the model to turn from `was` to `now`, in seconds:
/// none under Reduce Motion, which turns it at once.
pub(super) fn turn_wait(was: Heading, now: Heading, reduce_motion: bool) -> f64 {
    if reduce_motion {
        return 0.0;
    }
    let angle = f64::from(was.apart(now)) / f64::from(TURN) * TAU;
    angle / f64::from(MODEL_TURN_SPEED)
}

/// The first point of `route` that isn't `from`: where a journey sets off to.
pub(super) fn first_step<'a>(
    route: impl IntoIterator<Item = &'a (i64, i64)>,
    from: (i64, i64),
) -> Option<(i64, i64)> {
    route.into_iter().copied().find(|&point| point != from)
}

#[cfg(test)]
mod tests;
