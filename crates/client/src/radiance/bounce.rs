//! Bounces: the scene again with each wall giving back the light that
//! reached it last frame, in its colour (`Tuning::bounce`), so lit walls
//! tint the floor near them. Light builds up a bounce a frame.
//!
//! Last frame's light was made over last frame's grid: when the grid moves,
//! each wall reads it at the same world place, and nothing outside it; when
//! its probe counts change the light is made anew, so nothing is read.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::Material2d;

use super::targets::Targets;
use super::tuning::Tuning;
use crate::dungeon_map::radiance_floors::{Daylight, Grid, ProbeGrid};

/// Order matches `bounce.wesl`; 48 bytes. Areas in world x, z as min and
/// size: the one drawn now and the one last frame's light was made over.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct BounceParams {
    now_min: Vec2,
    now_size: Vec2,
    last_min: Vec2,
    last_size: Vec2,
    bounce: f32,
    /// The sky's light on open ground: left out beside walls under it.
    sky_r: f32,
    sky_g: f32,
    sky_b: f32,
    /// 1 when light is kept in 8 bits (`packing.wesl`); 64 bytes in all.
    packed: f32,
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

/// Follows `Tuning::bounce`, the area drawn now and the one last frame's
/// light was made over (the area as it was the frame before).
pub(super) fn tune(
    tuning: Res<Tuning>,
    (grid, daylight): (Res<ProbeGrid>, Res<Daylight>),
    mut materials: ResMut<Assets<BounceMaterial>>,
    mut last: Local<Option<Grid>>,
) {
    let Some(now) = grid.0 else {
        return;
    };
    let before = last.replace(now).unwrap_or(now);
    // The light picture is made anew when its size changes: nothing to read.
    let readable = before.probes == now.probes;
    let params = BounceParams {
        now_min: now.min,
        now_size: now.size(),
        last_min: before.min,
        last_size: if readable { before.size() } else { Vec2::ZERO },
        bounce: tuning.bounce,
        sky_r: daylight.sky.x,
        sky_g: daylight.sky.y,
        sky_b: daylight.sky.z,
        packed: if tuning.packed { 1.0 } else { 0.0 },
        ..default()
    };
    let ids: Vec<_> = materials.ids().collect();
    for id in ids {
        // Only when it changes, or the material is sent again every frame.
        if materials.get(id).is_some_and(|m| m.params != params)
            && let Some(mut material) = materials.get_mut(id)
        {
            material.params = params;
        }
    }
}
