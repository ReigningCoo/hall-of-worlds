//! What can be tuned while it runs (`client.radiance`): sizes, the cascades'
//! growth, intervals, strengths, and which picture is shown full-screen.

use bevy::prelude::*;

/// A picture shown over the view, for checking the passes.
// Only the debug API asks for a picture.
#[cfg_attr(not(feature = "debug-api"), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Show {
    #[default]
    Off,
    /// What blocks and glows.
    Scene,
    /// The surfaces' colours.
    Albedo,
    /// The jump flood's nearest filled pixels.
    Distance,
    /// One cascade's atlas.
    Cascade(usize),
    /// The light floors take.
    Light,
}

/// The prototype's knobs.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(super) struct Tuning {
    /// Debug override of Graphics › Lighting: `Some(true)` on whatever it
    /// says, `Some(false)` off.
    pub(super) forced: Option<bool>,
    /// Cascade 0's probes each way over the area.
    pub(super) probes: u32,
    /// Rays a cascade has for each of the one below's: 4 (Radiant 2d's, every
    /// cascade costing the same) or 2 (the paper's rule). Intervals grow by
    /// as much.
    pub(super) branching: u32,
    /// How many cascades.
    pub(super) cascades: usize,
    /// Cascade 0's interval, in its probes' spacing: too long shows rings.
    pub(super) interval: f32,
    /// How bright a light is at its own reach (its `LightSource` radius).
    pub(super) strength: f32,
    /// What the summed light is multiplied by.
    pub(super) gain: f32,
    /// How much of the light reaching a wall it gives back (with its colour).
    pub(super) bounce: f32,
    /// The most steps a ray takes through the distance field.
    pub(super) steps: u32,
    pub(super) show: Show,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            forced: None,
            probes: 256,
            branching: 4,
            cascades: 5,
            interval: 1.5,
            strength: 0.25,
            gain: 1.0,
            bounce: 0.5,
            steps: 32,
            show: Show::Off,
        }
    }
}

impl Tuning {
    /// Cascade `i`'s probes each way.
    pub(super) fn probes_of(&self, i: usize) -> u32 {
        (self.probes >> i).max(1)
    }

    /// Cascade `i`'s rays per probe: 4 at cascade 0.
    pub(super) fn rays_of(&self, i: usize) -> u32 {
        4 * self.branching.pow(i as u32)
    }

    /// Cascade `i`'s tile of directions per probe, as square as it goes.
    pub(super) fn tile_of(&self, i: usize) -> UVec2 {
        let rays = self.rays_of(i);
        let bits = rays.trailing_zeros();
        let across = 1 << bits.div_ceil(2);
        UVec2::new(across, rays / across)
    }

    /// Cascade `i`'s atlas size in pixels.
    pub(super) fn atlas_of(&self, i: usize) -> UVec2 {
        self.tile_of(i) * self.probes_of(i)
    }

    /// Where cascade `i`'s interval starts and ends, in units of cascade 0's
    /// interval: lengths grow by `branching` a cascade.
    pub(super) fn interval_of(&self, i: usize) -> Vec2 {
        let k = self.branching as f32;
        let sum = |n: i32| (k.powi(n) - 1.0) / (k - 1.0);
        Vec2::new(sum(i as i32), sum(i as i32 + 1))
    }
}

#[cfg(test)]
mod tests;
