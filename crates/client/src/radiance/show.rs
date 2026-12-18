//! The debug view (`client.radiance {show}`): one of the passes' pictures
//! stretched over the window, by a camera made only while it shows.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{Hdr, ScalingMode};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, MeshMaterial2d};

use super::SHOW_LAYER;
use super::jump_flood::FINISHED;
use super::targets::Targets;
use super::tuning::{Show, Tuning};

/// Over the view and the interface's own camera.
const SHOW_ORDER: isize = 10;

/// Order matches `show.wesl`; 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub(super) struct ShowParams {
    /// 0 the colours; 1 with what blocks (alpha) blue, for the scene; 2
    /// the jump flood's distance.
    mode: f32,
    spare_a: f32,
    spare_b: f32,
    spare_c: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct ShowMaterial {
    #[uniform(0)]
    params: ShowParams,
    #[texture(1)]
    picture: Handle<Image>,
}

impl Material2d for ShowMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/radiance/show.wesl".into()
    }
}

/// What is shown, with its camera and quad.
#[derive(Default)]
pub(super) struct Shown {
    show: Show,
    entities: Vec<Entity>,
}

/// Makes, changes or removes the debug view as `Tuning::show` says.
pub(super) fn show(
    mut commands: Commands,
    tuning: Res<Tuning>,
    targets: Res<Targets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ShowMaterial>>,
    mut shown: Local<Shown>,
) {
    if shown.show == tuning.show {
        return;
    }
    for entity in shown.entities.drain(..) {
        commands.entity(entity).despawn();
    }
    shown.show = tuning.show;
    let picture = match tuning.show {
        Show::Off => return,
        Show::Scene => targets.scene.clone(),
        Show::Albedo => targets.albedo.clone(),
        Show::Distance => targets.jumps[FINISHED].clone(),
        Show::Cascade(i) => targets.cascades[i.min(targets.cascades.len() - 1)].clone(),
        Show::Light => targets.light.clone(),
    };
    let mode = match tuning.show {
        Show::Scene => 1.0,
        Show::Distance => 2.0,
        _ => 0.0,
    };
    let material = materials.add(ShowMaterial {
        params: ShowParams { mode, ..default() },
        picture,
    });
    let camera = commands
        .spawn((
            Camera2d,
            Camera {
                order: SHOW_ORDER,
                ..default()
            },
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: 1.0,
                    height: 1.0,
                },
                ..OrthographicProjection::default_2d()
            }),
            Hdr,
            Tonemapping::None,
            DebandDither::Disabled,
            Msaa::Off,
            RenderLayers::layer(SHOW_LAYER),
        ))
        .id();
    let quad = commands
        .spawn((
            Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
            MeshMaterial2d(material),
            RenderLayers::layer(SHOW_LAYER),
        ))
        .id();
    shown.entities = vec![camera, quad];
}
