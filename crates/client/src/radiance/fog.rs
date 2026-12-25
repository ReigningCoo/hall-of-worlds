//! Fog in the light (fog plan PR 6): every cascade's rays cross the fog
//! field (`dungeon_map::FogPicture`), keeping only what gets through (β
//! below 1) and adding the light the fog scatters back towards them, read
//! from last frame's light where it lies, so light dims through fog and
//! haloes round lanterns. Moving lights' direct light dims along its line
//! too. With no fog anywhere the rays skip it all.

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

use super::cascades::CascadeMaterial;
use super::targets::Targets;
use super::tuning::Tuning;
use crate::common::Preferences;
use crate::dungeon_map::radiance_floors::{Grid, ProbeGrid};
use crate::dungeon_map::{CELL_SIZE, fog::FogPicture};

/// The longest step through fog, in cells (`fog.wesl` takes at most 32), and
/// where it only dims light (Low), as thin edges then matter less.
const STEP: f32 = 0.5;
const PLAIN_STEP: f32 = 1.0;

/// Order matches `fog.wesl`; 64 bytes. Rectangles in world `x`, `z` as min
/// and size: the fog field's, and the one last frame's light was made over.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct FogParams {
    field_min: Vec2,
    field_size: Vec2,
    last_min: Vec2,
    last_size: Vec2,
    /// Light through a world unit of the thickest fog is `e^-depth`; 0 when
    /// there is no fog or it is left out.
    depth: f32,
    scatter: f32,
    /// The gather's gain and least light, taken off last frame's light.
    gain: f32,
    least: f32,
    /// The longest step through fog, in world units.
    step: f32,
    /// 1 when light is kept in 8 bits (`packing.wesl`).
    packed: f32,
    spare_a: f32,
    spare_b: f32,
}

/// Hands every cascade the fog field and how to cross it, when either or
/// the grid changes, binding the materials again when the picture is
/// written anew.
pub(super) fn tune(
    (tuning, preferences): (Res<Tuning>, Res<Preferences>),
    (grid, picture, targets): (Res<ProbeGrid>, Res<FogPicture>, Res<Targets>),
    mut materials: ResMut<Assets<CascadeMaterial>>,
    mut last: Local<Option<Grid>>,
) {
    let Some(now) = grid.0 else {
        return;
    };
    let before = last.replace(now).unwrap_or(now);
    let readable = before.probes == now.probes;
    let on = picture.any && picture.image.is_some() && tuning.fog > 0.0;
    let params = FogParams {
        field_min: picture.min,
        field_size: picture.size,
        last_min: before.min,
        last_size: if readable { before.size() } else { Vec2::ZERO },
        depth: if on { tuning.fog / CELL_SIZE } else { 0.0 },
        scatter: tuning.scatter,
        gain: tuning.gain.max(0.01),
        least: preferences.graphics.least_light(),
        step: step_for(tuning.scatter) * CELL_SIZE,
        packed: if tuning.packed { 1.0 } else { 0.0 },
        ..default()
    };
    let field = picture
        .image
        .clone()
        .filter(|_| on)
        .unwrap_or_else(|| targets.none.clone());
    let ids: Vec<_> = materials.ids().collect();
    for id in ids {
        let stale = materials.get(id).is_some_and(|m| {
            m.fog != params || m.fog_field != field || (on && picture.is_changed())
        });
        if stale && let Some(mut material) = materials.get_mut(id) {
            material.fog = params;
            material.fog_field = field.clone();
        }
    }
}

/// The longest step in cells for fog scattering this share of light.
fn step_for(scatter: f32) -> f32 {
    if scatter > 0.0 { STEP } else { PLAIN_STEP }
}
