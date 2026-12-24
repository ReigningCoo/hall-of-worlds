//! Radiance cascades (radiance cascades plan): the light in sites, worked out
//! in 2D over the level's floor, seen from above, for the look alone (the
//! game's rules keep the cell light), finer or quicker by Graphics ›
//! Lighting (`quality`). See `docs/context/client/radiance.md` and the plan,
//! `docs/context/design/looks-sound.md`.
//!
//! Every pass is a camera drawing one picture, a full-screen quad with a
//! fragment-only material (WebGL 2 has no compute): the scene (walls and
//! closed doors blocking, lights glowing), walls lit by last frame's light
//! (bounces), a jump-flooded distance field, each cascade from the top down
//! to 0 merging the one above, and cascade 0 gathered into the light texture
//! every surface reads (`common::RadianceLight`, `dungeon_map`'s floors).

mod areas;
mod blockers;
mod bounce;
mod cascades;
#[cfg(feature = "debug-api")]
mod debug_api;
mod direct;
mod disc_material;
mod discs;
mod fog;
#[cfg(feature = "debug-api")]
mod gpu_times;
mod jump_flood;
mod light;
mod pass;
mod passers;
mod quality;
mod rebind;
mod scene;
mod setting;
mod show;
mod stats;
mod targets;
mod tuning;
mod walls;

use bevy::prelude::*;
use bevy::sprite_render::Material2dPlugin;

use crate::common::GameView;
use crate::dungeon_map::fog::FogFielded;
use crate::dungeon_map::radiance_floors::{MaskPlaced, PassersPlaced};

/// The scene's pixels each way for each of cascade 0's probes.
const SCENE_PER_PROBE: u32 = 2;

/// The most scene pixels each way (the jump flood's passes are for this
/// many), so at most half as many probes.
const SCENE_PIXELS: u32 = 512;

/// The most cascades there can be (cameras made for each).
const MAX_CASCADES: usize = 8;

/// Each pass's own render layer, from this one on: the scene, the surfaces'
/// colours, bounces, the seeds and jumps of the distance field, the
/// cascades, the gather and the debug view.
const FIRST_LAYER: usize = 40;
const SCENE_LAYER: usize = FIRST_LAYER;
const ALBEDO_LAYER: usize = FIRST_LAYER + 1;
const BOUNCE_LAYER: usize = FIRST_LAYER + 2;
const SEED_LAYER: usize = FIRST_LAYER + 3;
const JUMP_LAYER: usize = FIRST_LAYER + 4;
const CASCADE_LAYER: usize = JUMP_LAYER + jump_flood::JUMPS;
const GATHER_LAYER: usize = CASCADE_LAYER + MAX_CASCADES;
const SHOW_LAYER: usize = GATHER_LAYER + 1;

/// Cameras run in this order, all before the mask (-1) and the view (0).
const FIRST_ORDER: isize = -100;

pub struct RadiancePlugin;

impl Plugin for RadiancePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            Material2dPlugin::<areas::AreaMaterial>::default(),
            Material2dPlugin::<disc_material::DiscMaterial>::default(),
            Material2dPlugin::<bounce::BounceMaterial>::default(),
            Material2dPlugin::<jump_flood::SeedMaterial>::default(),
            Material2dPlugin::<jump_flood::JumpMaterial>::default(),
            Material2dPlugin::<cascades::CascadeMaterial>::default(),
            Material2dPlugin::<light::GatherMaterial>::default(),
            Material2dPlugin::<show::ShowMaterial>::default(),
        ))
        .add_plugins(crate::dungeon_map::radiance_floors::Floors)
        .init_resource::<tuning::Tuning>()
        .init_resource::<direct::DirectLights>()
        .init_resource::<stats::FrameTime>()
        .add_systems(Startup, (targets::make, pass::spawn_passes).chain())
        .add_systems(
            Update,
            (
                quality::find_float_targets.run_if(not(resource_exists::<quality::FloatTargets>)),
                quality::follow_quality.run_if(resource_exists::<quality::FloatTargets>),
                tuning::ask_grid,
            )
                .chain()
                .before(MaskPlaced),
        )
        .add_systems(
            Update,
            (
                setting::follow_setting,
                targets::fit,
                rebind::rebind,
                scene::place_scene,
                walls::rebuild_walls,
                blockers::rebuild_blockers,
                areas::rebuild_areas,
                discs::sync_discs,
                (cascades::tune, bounce::tune, light::tune, fog::tune),
                (direct::send_direct, passers::send_passers),
                show::show,
                stats::add_stats,
            )
                .chain()
                .after(MaskPlaced)
                .after(FogFielded)
                .after(PassersPlaced)
                .run_if(in_state(GameView::Dungeon)),
        )
        .add_systems(OnExit(GameView::Dungeon), setting::switch_off);
        #[cfg(feature = "debug-api")]
        debug_api::add(app);
    }
}
