//! Grass blades on a site's open ground (grass and wind plan PR 2): thick on
//! Grass cells, about half under trees, an odd tuft on plain ground where the
//! land grows much; never on roads, water, borders or bare ground, and kept
//! clear round plants and campfires. Height and colour come from the climate,
//! blades gather in clumps, all hashed from their cells. Purely visual.
//!
//! Built on the CPU in chunks of 16 × 16 cells over the sight mask's area,
//! kept until what they grow from changes; Graphics › Grass sets how many.

use bevy::prelude::*;

use super::sight_lines::MaskPlaced;
use super::spawn_scene;
use crate::common::{GameView, Grass};

// Split into files (`cargo xtask lint` keeps files small).
mod blades;
mod cells;
mod chunks;
mod clumps;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod land;
mod look;
mod material;
mod mesh;
mod place;
#[cfg(test)]
mod tests;

pub(super) use material::GrassMaterial;

/// Cells across a chunk of grass.
const CHUNK: i64 = 16;

/// A setting forced by the debug API over Graphics › Grass.
#[derive(Resource, Default)]
struct GrassForce(Option<Grass>);

/// What is drawn now, for the debug API.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
struct GrassStats {
    chunks: usize,
    blades: usize,
}

/// Grass on sites.
pub(super) struct GrassPlugin;

impl Plugin for GrassPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GrassForce>()
            .init_resource::<GrassStats>()
            .init_resource::<chunks::Chunks>()
            .add_systems(Startup, material::make_grass_material.after(spawn_scene))
            .add_systems(
                Update,
                (
                    material::follow_light,
                    chunks::update_chunks
                        .after(MaskPlaced)
                        .run_if(resource_exists::<material::GrassMaterial>),
                )
                    .run_if(in_state(GameView::Dungeon)),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
    }
}
