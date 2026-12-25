//! How a number looks and moves: its words, colour and size, and where it
//! is, how faded and how big over its life.

use bevy::prelude::*;
use shared::combat::HarmKind;

use super::place::{COLUMN_WIDTH, Place};
use super::told::{Told, What};

/// How long a number shows, in seconds.
pub(super) const LIFE: f32 = 1.0;
/// How far a number rises, in the interface's pixels.
pub(super) const RISE: f32 = 40.0;
/// How long a critical's pop lasts, in seconds.
const POP: f32 = 0.18;

/// Its words: `-12` for harm, `+12` for healing, in whole points rounded up;
/// bleeding, which takes less than a point a second, to a tenth (`-0.2`).
pub(super) fn words(told: &Told) -> String {
    let sign = match told.what {
        What::Heal => '+',
        What::Harm(_) => '-',
    };
    if told.what == What::Harm(HarmKind::Bleed) {
        let tenths = told.amount.milli().div_ceil(100);
        return format!("{sign}{}.{}", tenths / 10, tenths % 10);
    }
    format!("{sign}{}", told.amount.shown())
}

/// Its colour: red blows, blue magic, purple poison, a darker blood red for
/// bleeding, green healing.
pub(super) fn colour(what: What) -> Color {
    match what {
        What::Harm(HarmKind::Blow) => Color::srgb(0.95, 0.18, 0.12),
        What::Harm(HarmKind::Magic) => Color::srgb(0.35, 0.6, 1.0),
        What::Harm(HarmKind::Poison) => Color::srgb(0.72, 0.35, 0.95),
        What::Harm(HarmKind::Bleed) => Color::srgb(0.62, 0.04, 0.06),
        What::Heal => Color::srgb(0.3, 0.9, 0.35),
    }
}

/// Its size in the interface's pixels: criticals larger, others' fights
/// smaller.
pub(super) fn size(told: &Told) -> f32 {
    let size = if told.critical { 30.0 } else { 20.0 };
    if told.own { size } else { size * 0.75 }
}

/// How opaque it is at its brightest: others' fights fainter.
pub(super) fn brightest(own: bool) -> f32 {
    if own { 1.0 } else { 0.7 }
}

/// Where it is `age` seconds in, from where it started, in the interface's
/// pixels (up is negative): rising quickly then slowing, in the
/// column of its `place`, which drifts outwards along a curve.
pub(super) fn offset(age: f32, place: Place) -> Vec2 {
    let t = (age / LIFE).clamp(0.0, 1.0);
    Vec2::new(
        place.side() * (COLUMN_WIDTH + 12.0 * t * t),
        place.down - RISE * rise(age),
    )
}

/// How much of `RISE` a number has risen `age` seconds in.
pub(super) fn rise(age: f32) -> f32 {
    let t = (age / LIFE).clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

/// How opaque it is `age` seconds in, as a share of its brightest: whole
/// for the first half, then fading out.
pub(super) fn fade(age: f32) -> f32 {
    let t = (age / LIFE).clamp(0.0, 1.0);
    if t < 0.5 { 1.0 } else { 1.0 - (t - 0.5) * 2.0 }
}

/// How big it is drawn `age` seconds in: a critical pops up larger and
/// settles back.
pub(super) fn scale(age: f32, critical: bool) -> f32 {
    if !critical || age >= POP {
        return 1.0;
    }
    let t = age / POP;
    1.0 + 0.6 * (std::f32::consts::PI * t).sin()
}

#[cfg(test)]
mod tests;
