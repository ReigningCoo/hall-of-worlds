//! A pass: a camera drawing one picture with a full-screen quad of its own
//! fragment-only material, on a render layer of its own.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ClearColorConfig, Hdr, RenderTarget, ScalingMode};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::prelude::*;
use bevy::sprite_render::{Material2d, MeshMaterial2d};

use super::bounce::BounceMaterial;
use super::cascades::CascadeMaterial;
use super::jump_flood::{JUMPS, JumpMaterial, SeedMaterial};
use super::light::GatherMaterial;
use super::targets::Targets;
use super::{
    BOUNCE_LAYER, CASCADE_LAYER, FIRST_ORDER, GATHER_LAYER, JUMP_LAYER, MAX_CASCADES, SEED_LAYER,
};

/// Marks every camera of radiance's, switched on and off together.
#[derive(Component)]
pub(super) struct RadianceCamera;

/// The distance field's cameras and materials (its seeds and jumps), drawn
/// only when the tuning asks for it (`Tuning::field`).
#[derive(Component, Clone, Copy)]
pub(super) struct FieldPass;

/// A cascade's camera and material, by cascade.
#[derive(Component, Clone, Copy)]
pub(super) struct CascadePass(pub(super) usize);

/// A camera looking at a unit square, so a unit quad fills its picture
/// whatever its size: drawing `layer` into `target` in `order`.
pub(super) fn pass_camera(target: Handle<Image>, order: isize, layer: usize) -> impl Bundle {
    (
        RadianceCamera,
        Camera2d,
        Camera {
            order,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::Image(target.into()),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::Fixed {
                width: 1.0,
                height: 1.0,
            },
            ..OrthographicProjection::default_2d()
        }),
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Off,
        RenderLayers::layer(layer),
        // Float pictures keep light over 1 only through an HDR view
        // (`setting` takes it off for 8-bit pictures).
        Hdr,
    )
}

/// Spawns one full-screen pass.
fn spawn_one<M: Material2d>(
    commands: &mut Commands,
    quad: &Handle<Mesh>,
    material: Handle<M>,
    (target, order, layer): (Handle<Image>, isize, usize),
    marker: impl Bundle + Clone,
) {
    commands.spawn((pass_camera(target, order, layer), marker.clone()));
    commands.spawn((
        Mesh2d(quad.clone()),
        MeshMaterial2d(material),
        RenderLayers::layer(layer),
        marker,
    ));
}

/// Spawns the scene's cameras and every pass after them, in order.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_passes(
    mut commands: Commands,
    targets: Res<Targets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut colours: ResMut<Assets<ColorMaterial>>,
    mut bounces: ResMut<Assets<BounceMaterial>>,
    mut seeds: ResMut<Assets<SeedMaterial>>,
    mut jumps: ResMut<Assets<JumpMaterial>>,
    mut cascades: ResMut<Assets<CascadeMaterial>>,
    (mut gathers, mut areas): (
        ResMut<Assets<GatherMaterial>>,
        ResMut<Assets<super::areas::AreaMaterial>>,
    ),
) {
    let quad = meshes.add(Rectangle::new(1.0, 1.0));
    super::scene::spawn_scene(&mut commands, &targets, &mut meshes, &mut colours);
    super::areas::spawn_areas(&mut commands, &mut meshes, &mut areas);
    super::blockers::spawn_blockers(&mut commands, &mut meshes, &mut areas);
    let mut order = FIRST_ORDER + 2;
    let mut next = || {
        order += 1;
        order
    };
    let material = bounces.add(BounceMaterial::new(&targets));
    let at = (targets.scene.clone(), next(), BOUNCE_LAYER);
    spawn_one(&mut commands, &quad, material, at, ());
    let material = seeds.add(SeedMaterial::new(&targets));
    let at = (targets.jumps[0].clone(), next(), SEED_LAYER);
    spawn_one(&mut commands, &quad, material, at, FieldPass);
    for jump in 0..JUMPS {
        let material = jumps.add(JumpMaterial::new(&targets, jump));
        let to = targets.jumps[(jump + 1) % 2].clone();
        spawn_one(
            &mut commands,
            &quad,
            material,
            (to, next(), JUMP_LAYER + jump),
            FieldPass,
        );
    }
    // The top cascade first: each merges the one above.
    for i in (0..MAX_CASCADES).rev() {
        let material = cascades.add(CascadeMaterial::new(&targets, i));
        let at = (targets.cascades[i].clone(), next(), CASCADE_LAYER + i);
        spawn_one(&mut commands, &quad, material, at, CascadePass(i));
    }
    let material = gathers.add(GatherMaterial::new(&targets));
    let at = (targets.light.clone(), next(), GATHER_LAYER);
    spawn_one(&mut commands, &quad, material, at, ());
}
