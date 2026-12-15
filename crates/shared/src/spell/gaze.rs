//! A floating eye's gaze (Bestiary plan PR 16): a lasting effect of the mind,
//! beside Calm's (`utility`), but no spell's. On its own beat (`gaze_due`)
//! an eye's gaze falls on whoever it is after, when they are in its field of
//! view, near enough and with a clear line between them (`can_gaze`), and
//! holds them still for a few seconds (`gazed`, `bonus::Source::Gazed`)
//! unless their Mind row and Warding resist it (`gaze_holds`). Being held
//! spends the energy it lasts, as Earth's paralysis does, so they act again
//! only once it is over. Numbers are first guesses.

use crate::bonus::{EndsOn, Source};
use crate::combat::power;
use crate::dungeon::{Level, spots_are_clear};
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::facing::Cone;
use crate::id::Id;
use crate::rng::Rng;
use crate::sheet::{Attributes, Row};
use crate::skill::Skills;
use crate::spot::{CELL_SPAN, Spot};

use super::harm::{takes_hold, warding_skill};

/// Seconds a gaze holds someone still.
pub const GAZE_SECONDS: u64 = 3;
/// Seconds between one eye's gazes, so whoever it held has a few seconds
/// free before the next.
pub const GAZE_EVERY_SECONDS: u64 = 8;
/// How far a gaze reaches, in cells.
pub const GAZE_CELLS: i64 = 6;

/// What an eye's gaze holds with: its Mind row (Intellect, Perception and
/// Will), with no skill.
pub fn gaze_power(eye: &Attributes) -> u64 {
    power(eye, &Row::Mind.attributes(), 0)
}

/// What someone resists a gaze with: their Mind row and their Warding skill.
pub fn gaze_resistance(attributes: &Attributes, skills: Option<&Skills>) -> u64 {
    let warding = skills.map_or(0, |skills| skills.total(warding_skill()));
    power(attributes, &Row::Mind.attributes(), warding)
}

/// Whether the eye `eye`'s gaze falls at action tick `tick`: once every
/// `GAZE_EVERY_SECONDS`, on a beat of its own from its id, so eyes together
/// don't all gaze at once.
pub fn gaze_due(eye: Id, tick: u64) -> bool {
    let every = GAZE_EVERY_SECONDS * ACTION_TICKS_PER_SECOND as u64;
    let bits = eye.0.as_u128();
    let beat = ((bits >> 64) as u64 ^ bits as u64) % every;
    tick % every == beat
}

/// Whether an eye seeing by `cone` can gaze at someone standing at `at` on
/// `level`: in its field of view, within `GAZE_CELLS`, and with nothing
/// between them that blocks a line.
pub fn can_gaze(level: &Level, cone: &Cone, at: Spot) -> bool {
    let reach = (GAZE_CELLS * CELL_SPAN).unsigned_abs();
    let near = cone.at.distance_squared(at) <= u128::from(reach).pow(2);
    near && cone.sees(at) && spots_are_clear(level, cone.at, at)
}

/// Whether a gaze of `power` holds someone resisting with `resistance`: the
/// ratio contest (`spell::takes_hold`).
pub fn gaze_holds(power: u64, resistance: u64, rng: &mut Rng) -> bool {
    takes_hold(power, resistance, rng)
}

/// Being held still by a gaze from action tick `now`.
pub fn gazed(now: u64) -> crate::bonus::Effect {
    crate::bonus::Effect {
        source: Source::Gazed,
        bonuses: Vec::new(),
        start: now,
        end: Some(now + GAZE_SECONDS * ACTION_TICKS_PER_SECOND as u64),
        ends_on: EndsOn::NOTHING,
    }
}

#[cfg(test)]
mod tests;
