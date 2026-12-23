//! Creatures' shadows from moving lights and fires (shadows plan PR 7,
//! `passers.wesl`): `dungeon_map::LampPassers` as soft circles in the way of
//! `direct`'s lines, worked out by formula. Nothing is drawn into the scene,
//! where a walking creature would step from pixel to pixel, so a shadow moves
//! as smoothly as whoever throws it. Its edges are never sharper than the
//! probes can show, and spread further from the creature.

use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;

use super::cascades::CascadeMaterial;
use super::direct::{DirectLights, MOST_DIRECT, Moving};
use super::pass::CascadePass;
use super::tuning::Tuning;
use crate::dungeon_map::CELL_SIZE;
use crate::dungeon_map::radiance_floors::{LampPassers, Passer, ProbeGrid};

/// The most creatures throwing shadows (`passers.wesl`'s `MOST_PASSERS`).
const MOST_PASSERS: usize = 32;
const _: () = assert!(MOST_PASSERS == 32 && MOST_DIRECT == 16);

/// Half a light's width, in cells: how fast shadows' edges spread.
const LIGHT_HALF: f32 = 0.12;

/// A creature this many times a light's reach away from it throws no shadow
/// from it; from the reach out they fade (`passers.wesl`'s `near`).
const FADES_BY: f32 = 1.5;

/// Order matches `passers.wesl`; 784 bytes. The arrays' 32 and 16 are
/// `MOST_PASSERS` and `MOST_DIRECT` (written out for the WebGL 2 check).
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct PasserParams {
    /// `x` how many; `y` the probes' spacing and `z` half a light's width, in
    /// world units.
    count: Vec4,
    /// Each one's place (`xy`), radius and strength.
    circles: [Vec4; 32],
    /// For each light lit directly: a bit (`x`) for each creature near enough
    /// to throw a shadow from it, and its reach (`y`) in world units.
    lights: [UVec4; 16],
}

impl PasserParams {
    /// The nearest `MOST_PASSERS` to `middle` of those near any of `lights`,
    /// over probes `spacing` apart.
    fn new(passers: &[Passer], lights: &[Moving], middle: Vec2, spacing: f32) -> Self {
        let lit = |it: &&Passer| lights.iter().any(|light| reaches(light, it));
        let mut near: Vec<&Passer> = passers.iter().filter(lit).collect();
        near.sort_by(|a, b| {
            (a.at.distance_squared(middle)).total_cmp(&b.at.distance_squared(middle))
        });
        near.truncate(MOST_PASSERS);
        let mut params = Self {
            count: Vec4::new(near.len() as f32, spacing, LIGHT_HALF * CELL_SIZE, 0.0),
            ..default()
        };
        for (params, light) in params.lights.iter_mut().zip(lights) {
            let bits = (near.iter().enumerate()).filter(|(_, it)| reaches(light, it));
            params.x = bits.fold(0, |bits, (i, _)| bits | 1 << i);
            params.y = light.reach * CELL_SIZE as u32;
        }
        for (circle, it) in params.circles.iter_mut().zip(near) {
            *circle = it.at.extend(it.radius).extend(it.strength);
        }
        params
    }
}

/// Whether `passer` throws a shadow from `light`. Never from Darkvision's
/// grey, which is sight, not a lamp.
fn reaches(light: &Moving, passer: &Passer) -> bool {
    let far = light.reach as f32 * CELL_SIZE * FADES_BY;
    !light.sight && light.place.distance(passer.at) < far
}

/// Hands the creatures to cascade 0, the only one lit directly.
pub(super) fn send_passers(
    (tuning, grid): (Res<Tuning>, Res<ProbeGrid>),
    (passers, lights): (Res<LampPassers>, Res<DirectLights>),
    passes: Query<(&CascadePass, &MeshMaterial2d<CascadeMaterial>)>,
    mut materials: ResMut<Assets<CascadeMaterial>>,
) {
    let Some(placed) = grid.0 else {
        return;
    };
    let wanted = match tuning.passers {
        true => PasserParams::new(
            &passers.0,
            &lights.0,
            (placed.min + placed.max) / 2.0,
            placed.spacing(),
        ),
        false => PasserParams::default(),
    };
    for (_, material) in passes.iter().filter(|(pass, _)| pass.0 == 0) {
        if (materials.get(&material.0)).is_some_and(|it| it.passers != wanted)
            && let Some(mut stored) = materials.get_mut(&material.0)
        {
            stored.passers = wanted;
        }
    }
}

#[cfg(test)]
mod tests;
