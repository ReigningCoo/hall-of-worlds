//! Bounces: the scene again with each wall giving back the light that
//! reached it last frame, in its colour (`Tuning::bounce`), so lit walls
//! tint the floor near them. Light builds up a bounce a frame.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::Material2d;

use super::targets::Targets;
use super::tuning::Tuning;

/// Order matches `bounce.wesl`; 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub(super) struct BounceParams {
    bounce: f32,
    spare_a: f32,
    spare_b: f32,
    spare_c: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct BounceMaterial {
    #[uniform(0)]
    params: BounceParams,
    #[texture(1)]
    raw: Handle<Image>,
    #[texture(2)]
    albedo: Handle<Image>,
    #[texture(3)]
    light: Handle<Image>,
}

impl BounceMaterial {
    pub(super) fn new(targets: &Targets) -> Self {
        Self {
            params: BounceParams::default(),
            raw: targets.raw.clone(),
            albedo: targets.albedo.clone(),
            light: targets.light.clone(),
        }
    }
}

impl Material2d for BounceMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/radiance/bounce.wesl".into()
    }
}

/// Follows `Tuning::bounce`.
pub(super) fn tune(tuning: Res<Tuning>, mut materials: ResMut<Assets<BounceMaterial>>) {
    if !tuning.is_changed() {
        return;
    }
    let ids: Vec<_> = materials.ids().collect();
    for id in ids {
        if let Some(mut material) = materials.get_mut(id) {
            material.params.bounce = tuning.bounce;
        }
    }
}
