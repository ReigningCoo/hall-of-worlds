//! Glints where The Way Inn is gone into and left: on the Hall's way-in tiles
//! (the void beyond the walkway's edge, `shared::hall::inn_way`) and on the
//! two cells inside the inn's entrance door (`inn::spots::WAY_OUT`) and the
//! door's own cell (`inn::spots::ENTRANCE`). Flecks
//! like mica on a faint golden tile,
//! drawn by one shader (`assets/shaders/mica.wesl`) that does all the moving,
//! so nothing here runs on the frames between changes. See
//! `docs/context/client/inn_glints.md`.

mod material;
mod place;
mod targets;

use bevy::prelude::*;

use crate::common::GameView;
use crate::view3d::View3dSystems;

pub struct InnGlintsPlugin;

impl Plugin for InnGlintsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<material::MicaMaterial>::default())
            .init_resource::<material::MicaLooks>()
            .init_resource::<place::Glints>()
            .add_systems(
                Update,
                (place::place_glints, place::show_glints)
                    .chain()
                    .after(View3dSystems::Place)
                    .run_if(in_state(GameView::Dungeon)),
            )
            .add_systems(Update, material::follow_motion)
            .add_systems(OnExit(GameView::Dungeon), place::remove_glints);
    }
}

#[cfg(test)]
mod tests;
