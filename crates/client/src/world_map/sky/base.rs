//! The cloud base on the world map (fog plan PR 7, `docs/context/design/worlds.md`):
//! `shared::weather`'s cloud base in metres, kept in the sky texture's alpha
//! and drawn as a height. The cloud sheet is lifted to it, land above it is
//! fogged, rain falls from it, and bolts of lightning reach it.

use shared::surface::METRES_PER_UNIT;
use shared::weather::cloud_base_of;

use super::super::HEIGHT_SCALE;
use crate::common::CurrentWorld;

/// Metres of cloud base a step of the sky texture's alpha: its 255 steps reach
/// 5,100 m, above any cloud base `shared::weather` gives.
pub(super) const BASE_STEP: i32 = 20;

/// Drawn units above the sea at alpha 1: `BASE_SPAN` in `clouds.wesl`,
/// `terrain.wesl` and `precipitation.wesl`, which must match.
const BASE_SPAN: f32 = 51.0;

// Checked when compiling: 255 steps of `BASE_STEP` metres are `BASE_SPAN`
// drawn units.
const _: () =
    assert!(BASE_SPAN as f64 * METRES_PER_UNIT == (255 * BASE_STEP) as f64 * HEIGHT_SCALE as f64);

/// A cloud base in metres above the sea, as the sky texture's alpha.
pub(super) fn base_alpha(metres: i32) -> u8 {
    (metres / BASE_STEP).clamp(0, 255) as u8
}

/// The drawn height of the cloud base over a grid point now: the sea's level
/// plus the cloud base, as the shaders work it out.
pub(in super::super) fn cloud_base_height(world: &CurrentWorld, x: i64, y: i64, hours: f64) -> f32 {
    let climate = world.climate.sample(x, y, world.params.sea_level);
    let metres = cloud_base_of(world.weather.sample(x, y, hours), climate);
    (world.params.sea_level + f64::from(metres) / METRES_PER_UNIT) as f32 * HEIGHT_SCALE
}

#[cfg(test)]
mod tests;
