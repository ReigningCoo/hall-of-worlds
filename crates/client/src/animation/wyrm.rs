//! A wyrm (a dragon with no legs, dragons plan PR 6): far too heavy to move as a snake
//! does. It goes in slow, deep bends, and lies drawn up close in them; roused, it rears
//! its forebody up over whoever is near and strikes down from there; and it throws its
//! coils round what it fights and holds it there, its head over it (`common::Gripping`).
//! Dying, it rears once more and comes down on its side.
//!
//! Each of these is a `Shape`, every bone's heading and rise, so that one passes into
//! another by turning the bones, never by the shortest way through its prey.

mod about;
mod bones;
mod long;
mod prey;
mod shape;
mod wound;

pub(super) use about::{About, State, takes};
pub(super) use bones::Bones;
pub(super) use long::along;
pub(super) use prey::before;
pub(super) use shape::wave_length;
use shape::{lying, reared, struck};
use wound::wound;

use super::pose::Pose;
use super::stride::Walker;

/// How far over it rolls as it dies (radians): onto its side, never onto its horns.
const ROLLS: f32 = 1.85;

/// How it goes, lies, rears, strikes or holds, by `walker`.
pub(super) fn pose(pose: &mut Pose, bones: &Bones, walker: &Walker) {
    let state = &walker.wyrm;
    let mut shape = lying(bones, walker);
    let up = smooth(state.roused);
    if up > 0.0 {
        shape = shape.mixed(&reared(bones, &shape), up);
    }
    if state.bite.0 > 0.0 && state.held < 1.0 {
        shape = shape.mixed(&struck(bones, &shape, state.bite.1), state.bite.0);
    }
    if state.held > 0.0 {
        let held = wound(bones, &shape, state);
        shape = shape.mixed(&held, smooth(state.held));
    }
    shape.onto(pose, bones, 0.0);
}

/// How it dies, `fallen` of the way through (0 as it lay, 1 dead).
pub(super) fn dying(pose: &mut Pose, bones: &Bones, walker: &Walker, fallen: f32) {
    let lies = lying(bones, walker);
    // Up a last time, then down its whole length.
    let up = smooth((fallen / 0.3).min(1.0)) * (1.0 - smooth((fallen - 0.35) / 0.45));
    let over = ROLLS * smooth((fallen - 0.4) / 0.6);
    let down = lies.limp(bones, smooth((fallen - 0.35) / 0.45));
    down.mixed(&reared(bones, &lies), up * 0.8)
        .onto(pose, bones, over);
}

/// From 0 to 1, slow at both ends.
fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

#[cfg(test)]
mod tests;
