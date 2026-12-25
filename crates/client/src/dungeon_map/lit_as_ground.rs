//! Things lying on the ground lit as the ground under them is: grass and
//! blood, each in a copy of the plants' material. Radiance lights them while
//! it lights the level; otherwise the outside light tints them, as it does
//! the plants.

use bevy::prelude::*;

use super::herbs::HerbMaterials;
use super::mesh::Surface;
use super::parts::SurfaceMaterials;
use super::sight_lines::{SightMask, SurfaceMaterial};
use crate::common::GameView;

/// The materials lit as the ground is: whoever makes one adds it.
#[derive(Resource, Default)]
pub(super) struct LitAsGround(pub(super) Vec<Handle<SurfaceMaterial>>);

/// Keeps `LitAsGround`'s materials lit.
pub(super) struct LitAsGroundPlugin;

impl Plugin for LitAsGroundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LitAsGround>()
            .add_systems(Update, follow_light.run_if(in_state(GameView::Dungeon)));
    }
}

/// Lights them again whenever the ground's light or the plants' tint changes.
fn follow_light(
    mut changed: MessageReader<AssetEvent<SurfaceMaterial>>,
    lit: Res<LitAsGround>,
    (surfaces, herbs): (Res<SurfaceMaterials>, Res<HerbMaterials>),
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let ground = &surfaces.solid[Surface::Ground.index()];
    let followed = |id: AssetId<SurfaceMaterial>| id == ground.id() || id == herbs.fill.id();
    let moved = changed.read().any(|event| match event {
        AssetEvent::Added { id } | AssetEvent::Modified { id } => followed(*id),
        _ => false,
    });
    if !moved {
        return;
    }
    let (Some(ground), Some(plants)) = (materials.get(ground), materials.get(&herbs.fill)) else {
        return;
    };
    let ground = ground.extension.clone();
    let tint = plants.base.base_color;
    for handle in &lit.0 {
        if let Some(mut material) = materials.get_mut(handle) {
            light_as(&mut material, &ground, tint);
        }
    }
}

/// Lights `material` as `ground` is by radiance, or by `tint` without it.
fn light_as(material: &mut SurfaceMaterial, ground: &SightMask, tint: Color) {
    material.extension.light_like(ground);
    material.base.base_color = if ground.radiance_lit() {
        Color::WHITE
    } else {
        tint
    };
}

#[cfg(test)]
mod tests;
