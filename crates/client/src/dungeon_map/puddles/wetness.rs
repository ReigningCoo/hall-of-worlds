//! How wet or snowy the ground is now, from the rain over the last game hours:
//! puddles fill towards how hard it rains and dry once it stops; snow settles
//! where it is cold and melts much more slowly. The weather is noise in time
//! too, so the past costs no more to sample than the present.

/// Below this temperature (0 to 1) it falls as snow, as in
/// `site_precipitation.wesl` (`SNOW_BELOW`); sleet above it counts as rain.
pub(super) const SNOW_BELOW: f64 = 0.2;

/// Game hours between samples of the past weather.
const STEP_HOURS: f64 = 1.0 / 6.0;

/// How far back puddles and snow look: several times their emptying time, so
/// what is older makes no difference.
const PUDDLE_HISTORY_HOURS: f64 = 8.0;
const SNOW_HISTORY_HOURS: f64 = 36.0;

/// How quickly puddles fill and dry, and snow settles and melts: game hours
/// to get about two thirds of the way.
const FILL_HOURS: f64 = 0.3;
const DRY_HOURS: f64 = 1.5;
const SETTLE_HOURS: f64 = 0.6;
const MELT_HOURS: f64 = 8.0;

/// Rain this hard (0 to 1) fills puddles to the full; lighter rain fills them
/// only part way.
const FULL_RAIN: f64 = 0.65;

/// The ground now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Wetness {
    /// Puddles, 0 (dry) to 1.
    pub(super) wet: f32,
    /// Snow lying, 0 (none) to 1.
    pub(super) snow: f32,
}

/// The ground at `hours` (game hours) where the rain at any time is
/// `rain_at(hours)` (as `shared::weather`'s `rain`) and the temperature is
/// `temperature` (as `shared::climate`'s): puddles where it rains, snow
/// where it is cold.
pub(super) fn wetness(rain_at: impl Fn(f64) -> f64, hours: f64, temperature: f64) -> Wetness {
    if temperature < SNOW_BELOW {
        Wetness {
            wet: 0.0,
            snow: settle(
                &rain_at,
                hours,
                SNOW_HISTORY_HOURS,
                SETTLE_HOURS,
                MELT_HOURS,
            ) as f32,
        }
    } else {
        Wetness {
            wet: settle(&rain_at, hours, PUDDLE_HISTORY_HOURS, FILL_HOURS, DRY_HOURS) as f32,
            snow: 0.0,
        }
    }
}

/// From nothing `history` hours ago, each step towards how hard it rained
/// then, at `fill` hours while rising and `empty` while falling.
fn settle(rain_at: &impl Fn(f64) -> f64, hours: f64, history: f64, fill: f64, empty: f64) -> f64 {
    let steps = (history / STEP_HOURS).ceil() as u32;
    let mut level = 0.0;
    for back in (0..=steps).rev() {
        let rain = rain_at(hours - f64::from(back) * STEP_HOURS);
        let target = (rain / FULL_RAIN).min(1.0);
        let pace = if target > level { fill } else { empty };
        level += (target - level) * (1.0 - (-STEP_HOURS / pace).exp());
    }
    level.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests;
