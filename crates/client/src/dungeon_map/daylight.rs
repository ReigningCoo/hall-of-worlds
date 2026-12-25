//! The light from outside: what the suns and moons give the site's place on the
//! world map, on everything out in the open (radiance carries it in through
//! openings and down stairs), and towns' lit windows. Worked out once a game
//! hour.

use bevy::prelude::*;

// Split into files (`cargo xtask lint` keeps files small).
mod open;
mod outside;
mod town_lights;

pub(crate) use open::sky_over;
pub(super) use open::{open_air, open_to_sky, under_sky};
#[cfg(test)]
use outside::direct_share;
pub(super) use outside::{OutsideLight, memory_dim, tint_outside, token_ambient, update_outside};
pub(super) use town_lights::{TownLights, update_town_lights};
#[cfg(test)]
use town_lights::{lights_delay, lights_place};

/// How much of the light clouds take away, as `SHADOW` in `terrain.wesl`.
const CLOUD_SHADOW: f64 = 0.2;

/// Out in the open, tokens have this ambient light in full light: they are lit
/// by real lights, where tiles have it baked in.
const OPEN_AMBIENT_BRIGHTNESS: f32 = 1500.0;

/// How many cells the light down stairs open to the sky reaches.
pub(super) const STAIRS_REACH: f32 = 3.0;

/// A town's buildings put their lights on once the suns and moons give flat
/// ground less than this, each up to this many game minutes after that, and off
/// as long after it comes back.
const LIGHTS_ON_BELOW: f32 = 0.3;
const LIGHTS_SPREAD_MINUTES: u64 = 60;
/// What a lit window gives.
pub(super) const WINDOW_LIGHT: Vec3 = Vec3::new(1.0, 0.85, 0.6);

/// Lightning: a full flash lights open ground this brightly (linear RGB, more
/// than full daylight, so it whites out).
const FLASH_LIGHT: Vec3 = Vec3::new(2.6, 2.8, 3.0);

#[cfg(test)]
mod tests;
