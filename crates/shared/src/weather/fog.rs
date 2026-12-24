//! Weather fog, precipitation and lying snow at a place (fog plan PR 3,
//! `docs/context/design/worlds.md`): a cloud base in metres above the sea from the
//! weather and climate, hill fog where the ground stands in the cloud,
//! radiation fog in moist, clear air round dawn, no rain, sleet, snow or hail
//! at or above the cloud base, and snow lying where it falls and is cold
//! enough. Floats, so the server works these out and tells the client. Every
//! number here is a first guess, to tune in play.

use super::{WeatherField, WeatherSample};
use crate::climate::ClimateSample;
use crate::fog::FogDensity;

/// Below this temperature (`climate`'s, `0..=1`, at sea level as the drawn
/// precipitation takes it) what falls is snow: the shaders' `SNOW_BELOW`.
pub const SNOW_BELOW: f64 = 0.2;

/// Below this, falling snow lies on the ground.
pub const LIES_BELOW: f64 = 0.15;

/// The cloud base in the driest, warmest, clearest air, above `LOWEST_BASE`,
/// in metres.
const DRY_BASE: f64 = 3000.0;
/// The lowest the cloud base comes, in metres above the sea: the sea's own
/// fog bank comes later, if at all.
const LOWEST_BASE: f64 = 150.0;
/// Metres heavy rain (1) lowers the cloud base by.
const RAIN_LOWERS: f64 = 200.0;

/// How thick hill fog is in full cover, deep in the cloud: about two cells of
/// sight (`fog::OPAQUE` is 255).
const HILL_FOG: f64 = 140.0;
/// Hill fog starts this many metres below the cloud base and is full this
/// many metres above it.
const HILL_BELOW: f64 = 100.0;
const HILL_ABOVE: f64 = 200.0;

/// How thick radiation fog is at its thickest: about six cells of sight.
const MIST: f64 = 45.0;
/// Radiation fog needs moisture above this, cover below `MIST_CLEAR`, and
/// lies only on ground below `MIST_HIGHEST` metres.
const MIST_MOIST: f64 = 0.45;
const MIST_CLEAR: f64 = 0.35;
const MIST_HIGHEST: f64 = 1500.0;

/// The weather at one place on the ground, worked out together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Outdoors {
    pub weather: WeatherSample,
    /// Metres above the sea.
    pub cloud_base: i32,
    /// Fog on outside cells there.
    pub fog: FogDensity,
    /// Whether rain, sleet, snow or hail falls there (below the cloud base).
    pub precipitates: bool,
    /// Whether snow lies there, quietening footsteps (`noise::Footsteps`).
    pub snow_lies: bool,
}

impl WeatherField {
    /// The cloud base at a place and time, in whole metres above the sea:
    /// lower in damp, cold, cloudy and rainy air. `climate` is at sea level.
    pub fn cloud_base(&self, x: i64, y: i64, hours: f64, climate: ClimateSample) -> i32 {
        cloud_base_of(self.sample(x, y, hours), climate)
    }

    /// Everything about the weather on the ground at a place: `climate` at
    /// sea level, the ground `ground_metres` above the sea, and `misty_hour`
    /// how much the time of day favours radiation fog
    /// (`Celestial::misty_hour`).
    pub fn outdoors(
        &self,
        (x, y): (i64, i64),
        hours: f64,
        climate: ClimateSample,
        ground_metres: i32,
        misty_hour: f64,
    ) -> Outdoors {
        outdoors_of(self.sample(x, y, hours), climate, ground_metres, misty_hour)
    }

    /// Whether rain, sleet, snow or hail falls at a place: only below the
    /// cloud base (owner).
    pub fn precipitates(
        &self,
        (x, y): (i64, i64),
        hours: f64,
        climate: ClimateSample,
        ground_metres: i32,
    ) -> bool {
        self.outdoors((x, y), hours, climate, ground_metres, 0.0)
            .precipitates
    }

    /// Whether snow lies at a place: snow falling, cold enough to lie.
    pub fn snow_lies(
        &self,
        (x, y): (i64, i64),
        hours: f64,
        climate: ClimateSample,
        ground_metres: i32,
    ) -> bool {
        self.outdoors((x, y), hours, climate, ground_metres, 0.0)
            .snow_lies
    }
}

/// The cloud base for this weather and climate, in metres above the sea.
pub fn cloud_base_of(weather: WeatherSample, climate: ClimateSample) -> i32 {
    let dry = (1.0 - climate.moisture).clamp(0.0, 1.0);
    let warm = 0.4 + 0.6 * climate.temperature.clamp(0.0, 1.0);
    let lifted = DRY_BASE * dry * warm * (1.0 - 0.5 * weather.cover);
    (LOWEST_BASE + lifted - RAIN_LOWERS * weather.rain).max(LOWEST_BASE) as i32
}

/// `WeatherField::outdoors` from a sample already taken.
pub fn outdoors_of(
    weather: WeatherSample,
    climate: ClimateSample,
    ground_metres: i32,
    misty_hour: f64,
) -> Outdoors {
    let cloud_base = cloud_base_of(weather, climate);
    let into = f64::from(ground_metres - cloud_base);
    let hill = HILL_FOG
        * weather.cover
        * ((into + HILL_BELOW) / (HILL_BELOW + HILL_ABOVE)).clamp(0.0, 1.0);
    let moist = ((climate.moisture - MIST_MOIST) / (1.0 - MIST_MOIST)).clamp(0.0, 1.0);
    let clear = (1.0 - weather.cover / MIST_CLEAR).clamp(0.0, 1.0);
    let low = f64::from(ground_metres) < MIST_HIGHEST;
    let mist = if low {
        MIST * moist.sqrt() * clear * misty_hour.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let precipitates = weather.rain > 0.0 && ground_metres < cloud_base;
    Outdoors {
        weather,
        cloud_base,
        fog: hill.max(mist).round().clamp(0.0, 255.0) as FogDensity,
        precipitates,
        snow_lies: precipitates && climate.temperature < LIES_BELOW,
    }
}

#[cfg(test)]
mod tests;
