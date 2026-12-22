//! The two meshes the patches are drawn in, and their material: the plants'
//! sight-cut one, black and see-through, fading by the soft picture.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use shared::protocol::LevelKind;

use super::super::DungeonScene;
use super::super::herbs::HerbMaterials;
use super::super::sight_lines::{MaskSide, SurfaceMaterial};
use super::drape::Corner;
use super::soft;
use crate::common::CurrentDungeon;

/// The sight mask's ground height for every corner (as `blood`'s): the mask
/// never takes a patch for a raised top.
const NEVER_RAISED: f32 = 1.0e9;

/// Drawn after floors and their blends, before anything else see-through.
const DEPTH_BIAS: f32 = -0.25;

/// The mesh of the patches under what stands still, or under what moves.
#[derive(Component)]
pub(super) struct ShadePart<const MOVING: bool>;

/// The patches' material.
#[derive(Resource)]
pub(super) struct ShadeMaterial(Handle<SurfaceMaterial>);

/// Spawns both (empty, hidden) meshes under the scene.
pub(super) fn spawn(
    mut commands: Commands,
    scene: Single<Entity, With<DungeonScene>>,
    herbs: Res<HerbMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut material = materials
        .get(&herbs.fill)
        .cloned()
        .expect("the plants' fill is made with the scene");
    material.base.alpha_mode = AlphaMode::Blend;
    material.base.base_color_texture = Some(images.add(soft::picture()));
    material.base.depth_bias = DEPTH_BIAS;
    let material = materials.add(material);
    let mut part = || {
        (
            Mesh3d(meshes.add(shade_mesh(&[]))),
            MeshMaterial3d(material.clone()),
            NoFrustumCulling,
            NotShadowCaster,
            Visibility::Hidden,
            ChildOf(*scene),
        )
    };
    commands.spawn((ShadePart::<false>, part()));
    commands.spawn((ShadePart::<true>, part()));
    commands.insert_resource(ShadeMaterial(material));
}

/// The sight mask cuts the patches but in the Hall, where it isn't used
/// (`pictures`).
pub(super) fn follow_mask(
    dungeon: Res<CurrentDungeon>,
    material: Res<ShadeMaterial>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut was_hall: Local<bool>,
) {
    let kind = dungeon.info.as_ref().map(|info| &info.kind);
    let in_hall = matches!(kind, Some(LevelKind::Hall { .. }));
    if *was_hall == in_hall {
        return;
    }
    if let Some(mut material) = materials.get_mut(&material.0) {
        *was_hall = in_hall;
        let side = (!in_hall).then_some(MaskSide::InSight);
        material.extension.set_side(side);
    }
}

/// Puts `corners` in place of what `part` drew.
pub(super) fn show(
    (mesh, mut visibility): (&Mesh3d, Mut<Visibility>),
    meshes: &mut Assets<Mesh>,
    corners: &[Corner],
) {
    visibility.set_if_neq(match corners.is_empty() {
        true => Visibility::Hidden,
        false => Visibility::Inherited,
    });
    if !corners.is_empty()
        && let Some(mut stored) = meshes.get_mut(&mesh.0)
    {
        *stored = shade_mesh(corners);
    }
}

/// The corners as one mesh.
fn shade_mesh(corners: &[Corner]) -> Mesh {
    let positions: Vec<[f32; 3]> = corners.iter().map(|c| c.at.to_array()).collect();
    let uvs: Vec<[f32; 2]> = corners.iter().map(|c| c.uv.to_array()).collect();
    let colours: Vec<[f32; 4]> = corners.iter().map(|c| [0.0, 0.0, 0.0, c.dark]).collect();
    let count = corners.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![[NEVER_RAISED, 0.0]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
}
