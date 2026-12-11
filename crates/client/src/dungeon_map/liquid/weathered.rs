//! How much crust lava under the sky has, by the weather (owner,
//! 2026-12-11): rain or snow cools more of it, frost a little more, great
//! heat thins it. Lava elsewhere keeps its look's own share (`LAVA.detail`).
//! Purely visual: nothing in the game rules knows of it.

/// Crust the heaviest rain or snow adds (`WeatherSample::rain` 1).
const RAIN_CRUST: f32 = 0.2;
/// Crust added at 0 °C and below, ramping in from `FROST_FROM` down.
const FROST_CRUST: f32 = 0.1;
const FROST_FROM: f32 = 2.0;
/// From `HEAT_FROM` the crust thins, to `HOT_CRUST` at `HEAT_FULL` and above
/// (before rain's is added).
const HEAT_FROM: f32 = 30.0;
const HEAT_FULL: f32 = 40.0;
const HOT_CRUST: f32 = 0.2;
/// Seconds the drawn share takes to go most of the way (about two thirds)
/// to a new one, so islands grow and shrink over a few seconds.
const EASE_SECONDS: f32 = 1.5;

/// The crust share for lava under the sky whose own is `base`, with `rain`
/// (0 to 1) falling at `heat` °C. `heat` is the one input for warmth, so a
/// volcano could add its own later.
pub fn crust_share(base: f32, rain: f32, heat: f32) -> f32 {
    let hot = ramp(heat, HEAT_FROM, HEAT_FULL);
    let warmth = base + (HOT_CRUST - base) * hot;
    let frost = FROST_CRUST * (1.0 - ramp(heat, 0.0, FROST_FROM));
    warmth + RAIN_CRUST * rain.clamp(0.0, 1.0) + frost
}

/// `from` moved towards `to` over `seconds`, easing out.
pub fn ease_crust(from: f32, to: f32, seconds: f32) -> f32 {
    let kept = (-seconds.max(0.0) / EASE_SECONDS).exp();
    to + (from - to) * kept
}

/// 0 at `from` and below, 1 at `to` and above, straight between.
fn ramp(value: f32, from: f32, to: f32) -> f32 {
    ((value - from) / (to - from)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests;
