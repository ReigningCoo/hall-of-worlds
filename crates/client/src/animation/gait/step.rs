//! One leg's step: how long a stride is for how fast a body goes, and where a leg is
//! at any point of it. A foot on the ground moves back exactly as fast as the body
//! moves forwards, so it never slides.
//!
//! Speeds are `pace`: leg lengths a second (`Body::reach`), so a mouse and a horse
//! choose their strides alike.

use std::f32::consts::PI;

/// Below this pace (leg lengths a second) steps get shorter rather than quicker:
/// the swing shrinks with the pace, so a slow walk takes small steps at a
/// walking cadence instead of quick little shuffles.
const SLOW_PACE: f32 = 1.0;
/// The least share of a full swing a very slow step keeps.
const LEAST_SWING: f32 = 0.15;

/// The share of a stride a foot is on the ground (its duty) and how far a leg swings
/// from upright, as the sine of the angle, for a pace. Quick paces take long
/// strides with the feet down for less of them, so a run's cadence stays near
/// a walk's.
pub(in crate::animation) fn stride_shape(pace: f32) -> (f32, f32) {
    let duty = (0.65 - 0.05 * pace).clamp(0.35, 0.65);
    let swing = (0.25 + 0.06 * pace).clamp(0.25, 0.6);
    let slow = (pace / SLOW_PACE).clamp(LEAST_SWING, 1.0);
    (duty, swing * slow)
}

/// How far the body goes in one whole stride (both feet), in the units of `reach`:
/// a foot on the ground covers twice its swing while the body goes the duty's share
/// of a stride.
pub(in crate::animation) fn stride_length(reach: f32, pace: f32) -> f32 {
    let (duty, swing) = stride_shape(pace);
    2.0 * reach * swing / duty
}

/// How far a leg of this reach swings, as a sine, to keep up with a stride of this
/// length on the ground for `duty` of it; never past 0.9.
pub(in crate::animation) fn swing_for(stride: f32, duty: f32, reach: f32) -> f32 {
    (stride * duty / (2.0 * reach.max(1.0))).min(0.9)
}

/// Where a leg is `at` (0 to 1) through its own stride: the sine of its angle from
/// upright (positive forwards) and how far its foot is lifted (0 on the ground, 1 at
/// the top of its swing). On the ground the foot's place goes back evenly; in the air
/// it eases forwards again.
pub(in crate::animation) fn leg_at(at: f32, duty: f32, swing: f32) -> (f32, f32) {
    let at = at.rem_euclid(1.0);
    if at < duty {
        let through = at / duty;
        (swing * (1.0 - 2.0 * through), 0.0)
    } else {
        let through = (at - duty) / (1.0 - duty);
        let eased = (1.0 - (PI * through).cos()) / 2.0;
        (swing * (2.0 * eased - 1.0), (PI * through).sin())
    }
}

#[cfg(test)]
mod tests;
