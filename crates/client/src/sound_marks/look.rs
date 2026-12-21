//! How a marker looks from how loud its sound was heard.

/// How long a marker shows, in seconds, fading all the while (the shader's
/// `LIFE`).
pub(super) const LIFE: f32 = 1.0;

/// The least a heard sound shows, so the faintest is still seen.
const FAINTEST: f32 = 0.15;

/// How strongly a sound heard at `share` per mille shows, 0 to 1.
pub(super) fn strength(share: u32) -> f32 {
    let share = share.min(1000) as f32 / 1000.0;
    FAINTEST + (1.0 - FAINTEST) * share
}

/// How many arcs a side: 3 for loud sounds, else 2.
pub(super) fn arcs(share: u32) -> u32 {
    if share >= 500 { 3 } else { 2 }
}

/// How much of a marker is left after `age` seconds, 1 to 0.
pub(super) fn left(age: f32) -> f32 {
    (1.0 - age / LIFE).clamp(0.0, 1.0)
}
