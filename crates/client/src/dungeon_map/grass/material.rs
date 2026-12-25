//! Grass's one material: the plants' colours (unlit, cut at the edge of
//! sight), both sides drawn, with grass's vertex stage thinning blades by
//! the camera's distance; lit as the ground is (`lit_as_ground`).

use bevy::prelude::*;

use super::super::herbs::HerbMaterials;
use super::super::lit_as_ground::LitAsGround;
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
    mut lit: ResMut<LitAsGround>,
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
    let material = materials.add(material);
    lit.0.push(material.clone());
    commands.insert_resource(GrassMaterial(material));
}
