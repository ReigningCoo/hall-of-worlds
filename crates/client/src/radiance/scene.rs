//! The scene seen from straight above, over the probe grid's area
//! (`dungeon_map::ProbeGrid`, covering the sight mask's): walls and closed doors blocking (`walls`),
//! lights as glowing discs (`discs`), and the surfaces' colours in a picture
//! of their own (the floor's, plain, and each wall's own: only walls give
//! light back, `bounce`).
//!
//! Drawn in 2D: a world place `(x, z)` is `(x, -z)`, so the picture's top row
//! is the area's smallest `z`, as the mask's is.

use bevy::camera::ScalingMode;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use super::pass::pass_camera;
use super::targets::Targets;
use super::walls::WallShape;
use super::{ALBEDO_LAYER, FIRST_ORDER, SCENE_LAYER};
use crate::dungeon_map::radiance_floors::ProbeGrid;

/// The floor's colour in the colours' picture (bounces never read it).
const FLOOR_COLOUR: Color = Color::srgb(0.42, 0.39, 0.35);

/// The two cameras looking down on the area.
#[derive(Component)]
pub(super) struct SceneCamera;

/// The floor under everything in the colours' picture.
#[derive(Component)]
pub(super) struct FloorQuad;

/// Spawns the scene's and the colours' cameras, the floor and the walls'
/// two entities (one blocking, one in each wall's colour).
pub(super) fn spawn_scene(
    commands: &mut Commands,
    targets: &Targets,
    meshes: &mut Assets<Mesh>,
    colours: &mut Assets<ColorMaterial>,
) {
    let albedo = (targets.albedo.clone(), FIRST_ORDER, ALBEDO_LAYER);
    commands.spawn((pass_camera(albedo.0, albedo.1, albedo.2), SceneCamera));
    let raw = (targets.raw.clone(), FIRST_ORDER + 1, SCENE_LAYER);
    commands.spawn((pass_camera(raw.0, raw.1, raw.2), SceneCamera));
    let opaque = |color: Color| ColorMaterial {
        color,
        alpha_mode: bevy::sprite_render::AlphaMode2d::Opaque,
        ..default()
    };
    commands.spawn((
        FloorQuad,
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(colours.add(opaque(FLOOR_COLOUR))),
        Transform::from_xyz(0.0, 0.0, -1.0),
        RenderLayers::layer(ALBEDO_LAYER),
    ));
    let shape = meshes.add(Rectangle::new(0.0, 0.0));
    let coloured = meshes.add(Rectangle::new(0.0, 0.0));
    let walls = [
        (&shape, SCENE_LAYER, Color::BLACK),
        (&coloured, ALBEDO_LAYER, Color::WHITE),
    ];
    for (mesh, layer, colour) in walls {
        commands.spawn((
            Mesh2d(mesh.clone()),
            MeshMaterial2d(colours.add(opaque(colour))),
            Transform::default(),
            RenderLayers::layer(layer),
        ));
    }
    commands.insert_resource(WallShape {
        mesh: shape,
        coloured,
        built_for: None,
    });
}

/// Keeps both cameras and the floor over the grid's area.
pub(super) fn place_scene(
    grid: Res<ProbeGrid>,
    mut cameras: Query<(&mut Transform, &mut Projection), With<SceneCamera>>,
    floor: Single<&mut Transform, (With<FloorQuad>, Without<SceneCamera>)>,
) {
    if !grid.is_changed() {
        return;
    }
    let Some(placed) = grid.0 else {
        return;
    };
    let (min, max) = (placed.min, placed.max);
    let (centre, size) = ((min + max) / 2.0, max - min);
    let at = Vec3::new(centre.x, -centre.y, 0.0);
    for (mut transform, mut projection) in &mut cameras {
        transform.translation = at;
        if let Projection::Orthographic(orthographic) = &mut *projection {
            orthographic.scaling_mode = ScalingMode::Fixed {
                width: size.x,
                height: size.y,
            };
        }
    }
    let mut floor = floor.into_inner();
    floor.translation = at.with_z(-1.0);
    floor.scale = size.extend(1.0);
}
