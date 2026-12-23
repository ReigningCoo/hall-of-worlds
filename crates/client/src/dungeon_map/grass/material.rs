//! Grass's one material: the plants' colours (unlit, cut at the edge of
//! sight), both sides drawn, with grass's vertex stage thinning blades by
//! the camera's distance; lit by radiance as the ground is, else tinted by
//! the outside light as the plants are.

use bevy::prelude::*;

use super::super::herbs::HerbMaterials;
use super::super::mesh::Surface;
use super::super::parts::SurfaceMaterials;
use super::super::sight_lines::{GrassThinning, SurfaceMaterial, load_grass_vertex};
use crate::view3d::AFTER_XRAYS;

/// How blades thin with the camera's distance, in drawn world units (24 a
/// cell): all of them close by, a third from about 90 cells away.
const THINNING: GrassThinning = GrassThinning {
    near: 24.0 * 40.0,
    far: 24.0 * 90.0,
    least: 0.35,
};

/// Grass's material.
#[derive(Resource)]
pub(in crate::dungeon_map) struct GrassMaterial(pub(in crate::dungeon_map) Handle<SurfaceMaterial>);

/// Makes grass's material from the plants' own, once the scene's are made.
pub(super) fn make_grass_material(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    herbs: Res<HerbMaterials>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    load_grass_vertex(&asset_server);
    let Some(mut material) = materials.get(&herbs.fill).cloned() else {
        return;
    };
    material.base.cull_mode = None;
    material.base.double_sided = true;
    // Drawn once the x-rays of who is hidden have been, though it is as solid
    // as ever (`SightMask`'s `specialize`): blades over someone's feet would
    // otherwise show them in its colour.
    material.base.alpha_mode = AlphaMode::Blend;
    material.base.depth_bias = AFTER_XRAYS;
    material.extension.set_grass(THINNING);
    commands.insert_resource(GrassMaterial(materials.add(material)));
}

/// Keeps grass lit as the ground is (radiance), or tinted as the plants are
/// when radiance is not lighting the level.
pub(super) fn follow_light(
    mut changed: MessageReader<AssetEvent<SurfaceMaterial>>,
    grass: Option<Res<GrassMaterial>>,
    (surfaces, herbs): (Res<SurfaceMaterials>, Res<HerbMaterials>),
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let ground = &surfaces.solid[Surface::Ground.index()];
    let followed = |id: AssetId<SurfaceMaterial>| id == ground.id() || id == herbs.fill.id();
    let moved = changed.read().any(|event| match event {
        AssetEvent::Added { id } | AssetEvent::Modified { id } => followed(*id),
        _ => false,
    });
    let Some(grass) = grass.filter(|_| moved) else {
        return;
    };
    let (Some(ground), Some(plants)) = (materials.get(ground), materials.get(&herbs.fill)) else {
        return;
    };
    let ground = ground.extension.clone();
    let tint = plants.base.base_color;
    let Some(mut material) = materials.get_mut(&grass.0) else {
        return;
    };
    material.extension.light_like(&ground);
    material.base.base_color = if ground.radiance_lit() {
        Color::WHITE
    } else {
        tint
    };
}
