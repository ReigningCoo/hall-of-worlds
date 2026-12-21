//! A faint, sparse starfield where the Hall of Worlds and The Way Inn would
//! show black (owner, 2026-12-19): stars at infinity, so turning or tilting
//! the camera turns them, but walking or panning never moves them. One sphere
//! kept on the camera's position, drawn by `assets/shaders/starfield.wesl`
//! at the far plane, behind everything. See
//! `docs/context/client/starfield.md`.

mod material;
mod place;

use bevy::prelude::*;

use crate::common::GameView;
use crate::view3d::View3dSystems;

pub struct StarfieldPlugin;

impl Plugin for StarfieldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<material::StarfieldMaterial>::default())
            .add_systems(Startup, place::spawn_sky)
            .add_systems(
                Update,
                place::follow_camera
                    .after(View3dSystems::Place)
                    .run_if(in_state(GameView::Dungeon)),
            )
            .add_systems(Update, place::show_sky);
    }
}

#[cfg(test)]
mod tests;
