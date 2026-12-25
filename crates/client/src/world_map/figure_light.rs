//! The least light figures on the world map take from the sky: with the sun
//! high their upright sides face away from it and were almost black, while the
//! ground they stand on was bright (`model_light.wesl` reads it).

use bevy::prelude::*;

use super::lights::{FLASH_COLOUR, FLASH_LIT};
use super::map_sky::MapSky;
use crate::common::{Lightning, ModelMaterial, Preferences};

/// How much of the light on flat ground reaches a figure's sides.
const SHARE: f32 = 0.6;

/// How different the light has to be before the materials are changed, so that
/// they aren't written again every frame.
const TOLERANCE: f32 = 1.0 / 64.0;

/// Every frame in this view: gives every model the sky's light now.
pub(super) fn light_figures(
    sky: Res<MapSky>,
    lightning: Res<Lightning>,
    preferences: Res<Preferences>,
    mut materials: ResMut<Assets<ModelMaterial>>,
) {
    let least = preferences.graphics.least_light();
    fill_all(&mut materials, fill(sky.0.lit(), least, lightning.0));
}

/// On leaving the world map: other views light models by themselves.
pub(super) fn unlight_figures(mut materials: ResMut<Assets<ModelMaterial>>) {
    fill_all(&mut materials, Vec3::ZERO);
}

/// The light on a figure's sides, under a sky lighting flat ground by `lit`,
/// with the Brightness setting's `least` and `flash` of a stroke of lightning.
fn fill(lit: Vec3, least: f32, flash: f32) -> Vec3 {
    let lit = lit.max(Vec3::splat(least));
    lit.lerp(FLASH_COLOUR * FLASH_LIT, flash) * SHARE
}

/// Whether a material lit by `now` is to be given `wanted`: no light at all
/// always is, so that nothing is left behind.
fn is_stale(now: Vec3, wanted: Vec3) -> bool {
    now != wanted && (wanted == Vec3::ZERO || !now.abs_diff_eq(wanted, TOLERANCE))
}

fn fill_all(materials: &mut Assets<ModelMaterial>, wanted: Vec3) {
    let stale: Vec<_> = materials
        .iter()
        .filter(|(_, material)| is_stale(material.extension.fill(), wanted))
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut material) = materials.get_mut(id) {
            material.extension.set_fill(wanted);
        }
    }
}

#[cfg(test)]
mod tests;
