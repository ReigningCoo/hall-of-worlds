//! Targeting creatures: the menu of choices opening on one, Tab and
//! Shift+Tab to go through them from nearest to furthest, and targets chosen
//! for the player; a black ring turning round the target's feet. See
//! `docs/context/client/target.md`.

mod attacked;
mod auto;
mod choose;
mod keys;
mod pick;
mod reticule;
mod ring;
mod ring_material;
mod seen;

use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::common::GameView;
use crate::view3d::View3dSystems;

/// Targeting, and the reticule.
pub struct TargetPlugin;

impl Plugin for TargetPlugin {
    fn build(&self, app: &mut App) {
        let playing = not(in_state(GameView::Connecting));
        app.add_plugins(MaterialPlugin::<ring_material::RingMaterial>::default())
            .init_resource::<attacked::Feelings>()
            .add_systems(Startup, reticule::spawn_reticule)
            .add_systems(
                Update,
                (
                    pick::pick_on_open,
                    keys::cycle_by_keys,
                    auto::pick_after_death,
                    auto::pick_attacker,
                )
                    .chain()
                    .after(View3dSystems::Click)
                    .run_if(playing),
            )
            .add_systems(Update, attacked::notice_attacks)
            .add_systems(
                PostUpdate,
                reticule::place_reticule.before(TransformSystems::Propagate),
            );
    }
}

#[cfg(test)]
mod tests;
