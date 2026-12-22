//! Feet coming down (sound effects plan PR 4): a walking model whose leg was
//! in the air last frame and is on the ground now has taken a step, told as
//! `common::Footfall` so `sfx` plays the footstep in time with the foot.

use super::gait::Body;

/// A foot counts as on the ground below this lift.
const DOWN: f32 = 1e-3;
/// Walking less than this (`Walker::moving`) is shuffling, not stepping:
/// legs settling under a model that stopped make no footsteps.
const STEPPING: f32 = 0.5;

/// Whether a leg came down between `before` and `after` (each leg's sine and
/// lift, `Walker::legs`): a lower leg lifted last frame and down now, while
/// walking (`moving`) and not flying (`aloft`, millimetres up).
pub(super) fn came_down(
    body: &Body,
    before: &[(f32, f32)],
    after: &[(f32, f32)],
    moving: f32,
    aloft: f32,
) -> bool {
    if moving < STEPPING || aloft > 1.0 || before.len() != after.len() {
        return false;
    }
    let lower = body.legs.iter().map(|leg| !leg.upper);
    (before.iter().zip(after).zip(lower))
        .any(|((was, now), lower)| lower && was.1 > DOWN && now.1 <= DOWN)
}

#[cfg(test)]
mod tests;
