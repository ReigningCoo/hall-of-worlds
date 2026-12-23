//! Moving lights as direct light (`direct.wesl`): every `LightSource`
//! (Darkvision's grey too) and missiles in flight, while `Tuning::direct`,
//! are no discs in the scene. Cascade 0 adds each one's light by formula
//! to its probes that can see it, so the coarser cascades never see them and
//! their light can't break up as they move (the owner's bug, 2026-12-19).
//! The nearest `MOST_DIRECT` to the area's middle are lit so; any more stay
//! discs.

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

use super::cascades::CascadeMaterial;
use super::pass::CascadePass;
use super::tuning::Tuning;
use crate::dungeon_map::CELL_SIZE;

/// The most moving lights lit directly (`direct.wesl`'s `MOST_DIRECT`).
pub(super) const MOST_DIRECT: usize = 16;
const _: () = assert!(MOST_DIRECT == 16);

/// The nearest a light is counted from, in cells: nearer, its light stays
/// as there, as a disc's would inside it.
const NEAREST: f32 = 0.25;

/// A moving light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Moving {
    /// Where (world `x`, `z`).
    pub(super) place: Vec2,
    /// Linear.
    pub(super) colour: Vec3,
    /// In cells.
    pub(super) reach: u32,
    /// Darkvision's grey: sight, not a lamp, so creatures don't block it.
    pub(super) sight: bool,
}

/// The moving lights lit directly this frame, set by `discs::sync_discs`.
#[derive(Resource, Default, Clone, PartialEq)]
pub(super) struct DirectLights(pub(super) Vec<Moving>);

/// Order matches `direct.wesl`; 528 bytes. The arrays' 16 is `MOST_DIRECT`
/// (written out for the WebGL 2 check).
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct DirectParams {
    count: Vec4,
    places: [Vec4; 16],
    glows: [Vec4; 16],
}

impl DirectParams {
    /// The lights, each `strength` of its colour at its reach, falling as
    /// 1 / d as a disc's light does in the 2D scene; lines checked in up to
    /// `steps` steps.
    fn new(lights: &[Moving], strength: f32, steps: u32) -> Self {
        let mut params = Self {
            count: Vec4::new(
                lights.len().min(MOST_DIRECT) as f32,
                NEAREST * CELL_SIZE,
                (steps * 2) as f32,
                0.0,
            ),
            ..default()
        };
        for (i, light) in lights.iter().take(MOST_DIRECT).enumerate() {
            params.places[i] = light.place.extend(0.0).extend(0.0);
            let glow = light.colour * strength * light.reach as f32 * CELL_SIZE;
            params.glows[i] = glow.extend(0.0);
        }
        params
    }
}

/// Hands the lights to cascade 0 (none to the others, or with discs).
pub(super) fn send_direct(
    tuning: Res<Tuning>,
    lights: Res<DirectLights>,
    passes: Query<(&CascadePass, &MeshMaterial2d<CascadeMaterial>)>,
    mut materials: ResMut<Assets<CascadeMaterial>>,
) {
    let wanted = DirectParams::new(&lights.0, tuning.strength, tuning.steps);
    for (pass, material) in &passes {
        let params = if pass.0 == 0 {
            wanted
        } else {
            DirectParams::default()
        };
        if materials
            .get(&material.0)
            .is_some_and(|it| it.direct != params)
            && let Some(mut stored) = materials.get_mut(&material.0)
        {
            stored.direct = params;
        }
    }
}

#[cfg(test)]
mod tests;
