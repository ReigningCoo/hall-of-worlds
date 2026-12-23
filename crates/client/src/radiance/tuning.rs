//! What can be tuned while it runs (`client.radiance`): sizes, the cascades'
//! growth, intervals, strengths, and which picture is shown full-screen.

use bevy::prelude::*;

use crate::dungeon_map::radiance_floors::{GridAsk, ProbeGrid};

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

/// What Graphics › Lighting's level sets (`quality`), and `client.radiance`
/// can change while it runs.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(super) struct Tuning {
    /// Cascade 0's probes a cell each way, pinned to the world grid
    /// (`dungeon_map::ProbeGrid`).
    pub(super) per_cell: f32,
    /// The most probes cascade 0 has each way: past it the spacing doubles.
    pub(super) most: u32,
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
    /// The most steps a ray takes, through the distance field or without.
    pub(super) steps: u32,
    /// Whether rays skip open floor by a jump-flooded distance field, or
    /// march in even steps.
    pub(super) field: bool,
    /// Light kept in 8-bit pictures, squeezed to fit (`packing.wesl`): where
    /// float pictures can't be drawn to. No distance field and no bounces then.
    pub(super) packed: bool,
    /// The bilinear fix: each ray merged with each of the four probes above
    /// by its own ray, blended after (four marches a ray instead of one).
    pub(super) bilinear: bool,
    /// The radius of a moving light's disc in the scene, in cells: every
    /// `LightSource` (Darkvision's grey too) and missiles in flight. Wider
    /// than a probe's spacing, so as it moves the same rays keep catching it.
    pub(super) disc_moving: f32,
    /// The radius of a fixed light's disc, in cells: `FixedGlows` and
    /// `Daylight`'s glows.
    pub(super) disc_fixed: f32,
    /// Moving lights lit directly in cascade 0 (`direct`), not as discs.
    pub(super) direct: bool,
    /// Creatures throw shadows in directly lit light (`passers`).
    pub(super) passers: bool,
    /// How much light a cell of the thickest fog (steam) lets through is
    /// `e^-fog` (fog plan PR 6): 0 and fog is left out of the light.
    pub(super) fog: f32,
    /// How much of the light in fog it scatters back towards the rays.
    pub(super) scatter: f32,
    pub(super) show: Show,
}

impl Default for Tuning {
    /// High's, with float pictures.
    fn default() -> Self {
        Self::of_level(crate::common::Lighting::High, true)
    }
}

impl Tuning {
    /// Cascade `i`'s probes each way, cascade 0 having `base`.
    pub(super) fn probes_of(base: UVec2, i: usize) -> UVec2 {
        (base >> i as u32).max(UVec2::ONE)
    }

    /// What the grid is asked for.
    pub(super) fn grid_ask(&self) -> GridAsk {
        GridAsk {
            per_cell: self.per_cell,
            most: self.most,
            cascades: self.cascades,
        }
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

    /// Cascade `i`'s atlas size in pixels, cascade 0 having `base` probes.
    pub(super) fn atlas_of(&self, base: UVec2, i: usize) -> UVec2 {
        self.tile_of(i) * Self::probes_of(base, i)
    }

    /// Where cascade `i`'s interval starts and ends, in units of cascade 0's
    /// interval: lengths grow by `branching` a cascade.
    pub(super) fn interval_of(&self, i: usize) -> Vec2 {
        let k = self.branching as f32;
        let sum = |n: i32| (k.powi(n) - 1.0) / (k - 1.0);
        Vec2::new(sum(i as i32), sum(i as i32 + 1))
    }
}

/// Hands the grid what the tuning asks of it, before the mask is placed.
pub(super) fn ask_grid(tuning: Res<Tuning>, mut ask: ResMut<GridAsk>) {
    ask.set_if_neq(tuning.grid_ask());
}

/// Cascade 0's probes each way now, or one while there is no grid.
pub(super) fn base_probes(grid: &ProbeGrid) -> UVec2 {
    grid.0.map_or(UVec2::ONE, |grid| grid.probes)
}

#[cfg(test)]
mod tests;
