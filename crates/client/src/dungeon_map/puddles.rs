//! Puddles while and after rain, and patches of snow where it is cold, on a
//! site's outside ground in sight. Purely visual (nothing in the game rules
//! knows of them): how wet or snowy the ground is comes from the weather at
//! the site's place over the last game hours (`wetness.rs`), worked out once a
//! game minute into the material, so the patches' mesh is only built again
//! when what is in sight changes.

use bevy::prelude::*;

use super::spawn_scene;
use crate::common::GameView;
use crate::player::PlayerSystems;
use crate::view3d::View3dSystems;

// Split into files (`cargo xtask lint` keeps files small).
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod material;
mod patches;
mod update;
mod wetness;

pub(super) use material::PuddleMaterial;

/// Puddles and snow on the site's outside ground.
pub(super) struct PuddlesPlugin;

impl Plugin for PuddlesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<PuddleMaterial>::default())
            .add_systems(Startup, update::spawn.after(spawn_scene))
            .add_systems(
                Update,
                update::update
                    .after(PlayerSystems::Travel)
                    .after(View3dSystems::Place)
                    .run_if(in_state(GameView::Dungeon)),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
    }
}
