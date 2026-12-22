//! Soft dark patches on the ground under everything standing on it (shadows
//! plan PR 1): trees (dark at the trunk, faint under the crown), plants,
//! furniture, bags, fires, creatures and bodies, in any light, so nothing
//! looks as if it floats. Purely visual, and always on.
//!
//! One black see-through mesh under the scene for what stands still, put
//! together from pieces kept per thing, and a small one for creatures, built
//! again as they move. Both lie on the drawn ground (`drape`), and are cut at
//! the edge of sight as plants are: nothing out of sight has one.

use bevy::prelude::*;

use super::showing::hide_unseen_tokens;
use super::spawn_scene;
use crate::common::GameView;

mod clip;
mod drape;
mod mesh;
mod moving;
mod patch;
mod soft;
mod still;
mod under_furniture;

/// The patches under everything on a level.
pub(super) struct GroundShadePlugin;

impl Plugin for GroundShadePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<still::StillShades>()
            .add_systems(Startup, mesh::spawn.after(spawn_scene))
            .add_systems(
                Update,
                (
                    mesh::follow_mask,
                    still::draw_still_shades,
                    moving::draw_moving_shades,
                )
                    .after(hide_unseen_tokens)
                    .run_if(in_state(GameView::Dungeon)),
            );
    }
}
