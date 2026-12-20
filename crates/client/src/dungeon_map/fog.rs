//! Fog drawn on sites (fog plan PR 5): the weather's fog on outside cells and
//! spells' fog (steam, the Fog spell) as a few thin slices over the ground,
//! thickening with the fog a line from the player crosses, as sight thins
//! (`shared::fog`), cut by the sight mask, lit by radiance and drifting
//! (still under Reduce Motion). Purely visual.
//!
//! - `spell.rs`: `SpellFog`, the clouds spells left, from `SpellNews::Clouds`.
//! - `field.rs`: `FogField`, the density a cell over the sight mask's area,
//!   eased in and out, as a picture.
//! - `slices.rs`: the slices' mesh over the cells with fog.
//! - `material.rs`: `FogMaterial` (`assets/shaders/fog.wesl`).
//! - `draw.rs`: the systems keeping the picture, mesh and material.
//! - `picture.rs`: `FogPicture`, the field's picture and place for radiance's
//!   scene, so light dims through fog and scatters in it (fog plan PR 6).

mod draw;
mod field;
mod material;
mod picture;
mod slices;
mod spell;

use bevy::prelude::*;

use super::radiance_floors::MaskPlaced;
use crate::common::GameView;

pub use picture::{FogFielded, FogPicture};

pub(super) struct FogPlugin;

impl Plugin for FogPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<material::FogMaterial>::default())
            .init_resource::<spell::SpellFog>()
            .init_resource::<field::FogField>()
            .init_resource::<FogPicture>()
            .add_systems(Update, spell::take_spell_fog)
            .add_systems(
                Update,
                (
                    draw::spawn_fog,
                    (draw::update_field, picture::show_picture)
                        .chain()
                        .in_set(FogFielded),
                    draw::update_fog,
                )
                    .chain()
                    .after(MaskPlaced)
                    .run_if(in_state(GameView::Dungeon)),
            );
    }
}

#[cfg(test)]
mod tests;
