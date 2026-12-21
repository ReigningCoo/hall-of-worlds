//! How hard the wind blows on a site, from its weather: always a breeze for
//! grass, more under cloud, most in rain; trees only once it is past a
//! threshold, so calm days leave them still. Reduce Motion stills both,
//! unless the debug API forces a strength (for screenshots).

use bevy::prelude::*;
use shared::weather::{WIND, WeatherSample};

use super::super::sight_lines::Wind;

/// Grass's least sway, on a clear, dry day.
const BREEZE: f32 = 0.15;
/// What cloud cover and rain add, at their most.
const BY_COVER: f32 = 0.35;
const BY_RAIN: f32 = 0.5;
/// Trees start leaning past this strength, and lean their most at 1.
pub(super) const TREES_FROM: f32 = 0.45;

/// The wind for weather `sample` (none: no weather known), or `forced`'s
/// strength (0 to 1) over it; still with Reduce Motion unless forced.
pub(super) fn wind_of(sample: Option<WeatherSample>, forced: Option<f32>, still: bool) -> Wind {
    let towards = Vec2::new(WIND.signum() as f32, 0.0);
    if still && forced.is_none() {
        return Wind {
            towards,
            ..default()
        };
    }
    let strength = forced.unwrap_or_else(|| {
        let sample = sample.unwrap_or_default();
        BREEZE + BY_COVER * sample.cover as f32 + BY_RAIN * sample.rain as f32
    });
    let strength = strength.clamp(0.0, 1.0);
    let past = ((strength - TREES_FROM) / (1.0 - TREES_FROM)).clamp(0.0, 1.0);
    Wind {
        towards,
        grass: strength,
        trees: past * past * (3.0 - 2.0 * past),
    }
}

/// Whether `a` and `b` look the same: the material is written only when not.
pub(super) fn looks_like(a: Wind, b: Wind) -> bool {
    a.towards == b.towards && (a.grass - b.grass).abs() < 0.01 && (a.trees - b.trees).abs() < 0.01
}
