//! The cascades: each pixel of a cascade's atlas is one probe and one
//! direction. It marches its own interval through the distance field, finds
//! light (RGB) and how much got through (β, alpha), and, if any did, adds
//! the cascade above's light from there on: its four nearest probes
//! interpolated, and its directions within this one averaged
//! (`L[a,c] = L[a,b] + β·L[b,c]`). Fog along the way lowers β and adds the
//! light it scatters (`fog`).

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::Material2d;

use super::direct::DirectParams;
use super::fog::FogParams;
use super::jump_flood::FINISHED;
use super::pass::CascadePass;
use super::passers::PasserParams;
use super::targets::Targets;
use super::targets::scene_pixels;
use super::tuning::Tuning;
use crate::dungeon_map::radiance_floors::Grid;
use crate::dungeon_map::radiance_floors::{Daylight, ProbeGrid};

/// Order matches `cascade.wesl`; 96 bytes.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub(super) struct CascadeParams {
    area_min: Vec2,
    area_size: Vec2,
    probes: Vec2,
    tile: Vec2,
    next_probes: Vec2,
    next_tile: Vec2,
    /// Where the interval starts and ends, in world units.
    interval: Vec2,
    scene_size: Vec2,
    branching: f32,
    /// 1 for the top cascade, which merges nothing.
    top: f32,
    steps: f32,
    /// 1 for cascade 0, whose probes under the sky have its light.
    first: f32,
    /// The sky's light on open ground; `w` flags: 1 by the distance field,
    /// 2 light kept in 8 bits, 4 the bilinear fix.
    sky: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct CascadeMaterial {
    #[uniform(0)]
    params: CascadeParams,
    #[texture(1)]
    scene: Handle<Image>,
    #[texture(2)]
    distance: Handle<Image>,
    #[texture(3)]
    above: Handle<Image>,
    /// Moving lights lit directly, cascade 0's only (`direct`).
    #[uniform(4)]
    pub(super) direct: DirectParams,
    /// The scene before bounces, for walls alone (`direct`'s lines).
    #[texture(5)]
    raw: Handle<Image>,
    /// Fog crossed (`fog`): how, the field (linear) and last frame's light.
    #[uniform(6)]
    pub(super) fog: FogParams,
    #[texture(7)]
    #[sampler(8)]
    pub(super) fog_field: Handle<Image>,
    #[texture(9)]
    light: Handle<Image>,
    /// Creatures in the way of those lights, cascade 0's only (`passers`).
    #[uniform(10)]
    pub(super) passers: PasserParams,
}

impl CascadeMaterial {
    /// Cascade `i`'s, merging cascade `i + 1`.
    pub(super) fn new(targets: &Targets, i: usize) -> Self {
        let above = targets.cascades.get(i + 1).unwrap_or(&targets.none);
        Self {
            params: CascadeParams::default(),
            scene: targets.scene.clone(),
            distance: targets.jumps[FINISHED].clone(),
            above: above.clone(),
            direct: DirectParams::default(),
            raw: targets.raw.clone(),
            fog: FogParams::default(),
            fog_field: targets.none.clone(),
            light: targets.light.clone(),
            passers: PasserParams::default(),
        }
    }
}

impl Material2d for CascadeMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/radiance/cascade.wesl".into()
    }
}

/// Cascade `i`'s numbers over the probe grid.
fn params_of(tuning: &Tuning, i: usize, grid: &Grid, sky: Vec3) -> CascadeParams {
    let length = tuning.interval * grid.spacing();
    let top = i + 1 >= tuning.cascades;
    let next = if top { i } else { i + 1 };
    CascadeParams {
        area_min: grid.min,
        area_size: grid.size(),
        probes: Tuning::probes_of(grid.probes, i).as_vec2(),
        tile: tuning.tile_of(i).as_vec2(),
        next_probes: Tuning::probes_of(grid.probes, next).as_vec2(),
        next_tile: tuning.tile_of(next).as_vec2(),
        interval: tuning.interval_of(i) * length,
        scene_size: scene_pixels(grid.probes).as_vec2(),
        branching: tuning.branching as f32,
        top: if top { 1.0 } else { 0.0 },
        steps: tuning.steps as f32,
        first: if i == 0 { 1.0 } else { 0.0 },
        sky: sky.extend(flags(tuning)),
    }
}

/// `cascade.wesl`'s flags.
fn flags(tuning: &Tuning) -> f32 {
    let field = if tuning.field { 1.0 } else { 0.0 };
    let packed = if tuning.packed { 2.0 } else { 0.0 };
    let bilinear = if tuning.bilinear { 4.0 } else { 0.0 };
    field + packed + bilinear
}

/// Follows the tuning, the area and the sky.
pub(super) fn tune(
    tuning: Res<Tuning>,
    (grid, daylight): (Res<ProbeGrid>, Res<Daylight>),
    passes: Query<(&CascadePass, &MeshMaterial2d<CascadeMaterial>)>,
    mut materials: ResMut<Assets<CascadeMaterial>>,
) {
    let Some(placed) = grid.0 else {
        return;
    };
    if !tuning.is_changed() && !grid.is_changed() && !daylight.is_changed() {
        return;
    }
    for (pass, material) in &passes {
        if let Some(mut stored) = materials.get_mut(&material.0) {
            stored.params = params_of(&tuning, pass.0, &placed, daylight.sky);
        }
    }
}
