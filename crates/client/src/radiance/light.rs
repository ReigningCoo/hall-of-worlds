//! The gather: cascade 0's directions summed into the light texture, a texel
//! per probe, at least Graphics › Brightness's share of daylight (as the cell
//! light is raised to it). Floors read it (`common::RadianceLight`).

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::Material2d;

use super::targets::Targets;
use super::tuning::Tuning;
use crate::common::Preferences;

/// Order matches `gather.wesl`; 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub(super) struct GatherParams {
    /// Cascade 0's tile of directions.
    tile: Vec2,
    gain: f32,
    /// The least light.
    least: f32,
    /// 1 when light is kept in 8 bits (`packing.wesl`); 32 bytes in all.
    packed: f32,
    spare_a: f32,
    spare_b: f32,
    spare_c: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct GatherMaterial {
    #[uniform(0)]
    params: GatherParams,
    #[texture(1)]
    cascade: Handle<Image>,
}

impl GatherMaterial {
    pub(super) fn new(targets: &Targets) -> Self {
        Self {
            params: GatherParams::default(),
            cascade: targets.cascades[0].clone(),
        }
    }
}

impl Material2d for GatherMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/radiance/gather.wesl".into()
    }
}

/// Follows the tuning and Brightness.
pub(super) fn tune(
    tuning: Res<Tuning>,
    preferences: Res<Preferences>,
    mut materials: ResMut<Assets<GatherMaterial>>,
) {
    if !tuning.is_changed() && !preferences.is_changed() {
        return;
    }
    let params = GatherParams {
        tile: tuning.tile_of(0).as_vec2(),
        gain: tuning.gain,
        least: preferences.graphics.least_light(),
        packed: if tuning.packed { 1.0 } else { 0.0 },
        ..default()
    };
    let ids: Vec<_> = materials.ids().collect();
    for id in ids {
        if let Some(mut material) = materials.get_mut(id) {
            material.params = params;
        }
    }
}
