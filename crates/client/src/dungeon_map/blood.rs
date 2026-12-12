//! Blood on the ground (combat feedback plan PR 4): the spots the server
//! tells of on the player's level (`ServerMessage::Blood`), each a dark red
//! splash draped over the drawn ground with a few drops beside it, drying
//! browner and fading as its time runs out (by the server's action clock),
//! gone when it has. Seen only where the player sees, as plants are.

use bevy::prelude::*;

use super::spawn_scene;
use crate::common::GameView;
use crate::player::PlayerSystems;
use crate::view3d::View3dSystems;

mod draw;
mod news;
mod shape;

/// Blood spots on the level's ground.
pub(super) struct BloodPlugin;

impl Plugin for BloodPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<news::BloodSpots>()
            .add_systems(Startup, draw::spawn.after(spawn_scene))
            .add_systems(Update, news::take_blood)
            .add_systems(
                Update,
                draw::draw_blood
                    .after(news::take_blood)
                    .after(PlayerSystems::Travel)
                    .after(View3dSystems::Place)
                    .run_if(in_state(GameView::Dungeon)),
            );
    }
}
