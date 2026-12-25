//! The light outside at the site's place, and what follows it.

use bevy::prelude::*;
use shared::celestial::{BodyNow, brightest, flat_light};

use super::super::herbs::HerbMaterials;
use super::super::mesh::with_ambient;
use super::super::sight_lines::SurfaceMaterial;
use super::super::{Surface, SurfaceMaterials, TOKEN_AMBIENT_BRIGHTNESS};
use super::{CLOUD_SHADOW, FLASH_LIGHT, OPEN_AMBIENT_BRIGHTNESS};

use crate::common::{
    CurrentDungeon, CurrentWorld, GameClock, Lightning, MapPosition, Preferences, Remembered,
    WorldReturn,
};
use crate::player::Player;

/// How much darker remembered places are with Remembered Places set to Dim.
const MEMORY_DIM: f32 = 0.5;

/// What remembered places' colours are multiplied by with the setting.
pub(in crate::dungeon_map) fn memory_dim(remembered: Remembered) -> f32 {
    match remembered {
        Remembered::Dim => MEMORY_DIM,
        Remembered::Show | Remembered::Hide => 1.0,
    }
}

/// The light outside at the site's place.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::dungeon_map) struct OutsideLight {
    /// On open ground, linear RGB from 0 (only the dull ambient light) to 1.
    pub light: Vec3,
    /// The way the brightest light is going across the grid, longer the lower
    /// it is: 1 on the horizon, 0 straight overhead.
    pub travel: Vec2,
    /// Towards the brightest sun or moon, of length 1: `x` east, `y` up, `z`
    /// south.
    pub towards: Vec3,
    /// How much of the light coming straight from it, by channel, 0 to 1,
    /// which its shadows take away: less the cloudier it is and the fainter
    /// it is, nothing overcast or with nothing up.
    pub direct: Vec3,
}

impl OutsideLight {
    /// The light on open ground with lightning flashing this brightly
    /// (`common::Lightning`): towards `FLASH_LIGHT`, never darker.
    pub fn in_flash(&self, flash: f32) -> Vec3 {
        self.light.max(self.light.lerp(FLASH_LIGHT, flash))
    }

    /// How much to multiply what is out in the open and unlit by, with
    /// lightning flashing this brightly (0 for none).
    pub fn lit_in(&self, flash: f32) -> Vec3 {
        with_ambient(self.in_flash(flash))
    }
}

/// Keeps the outside light up to date, for a new hour or anything changing the
/// world (the debug menu's panel), or arriving somewhere else.
pub(in crate::dungeon_map) fn update_outside(
    world: Option<Res<CurrentWorld>>,
    clock: Res<GameClock>,
    place: Res<WorldReturn>,
    mut outside: ResMut<OutsideLight>,
) {
    let Some(world) = world else {
        return;
    };
    if !(world.is_changed() || clock.is_changed() || place.is_changed()) {
        return;
    }
    let hours = f64::from(clock.hour);
    let bodies = world.celestial.at(hours);
    let cover = world.weather.sample(place.0.x, place.0.y, hours).cover;
    let flat = flat_light(&bodies).map(|channel| (channel * (1.0 - CLOUD_SHADOW * cover)) as f32);
    let main = bodies[brightest(&bodies)];
    let [east, up, south] = main.direction.map(|v| v as f32);
    let light = Vec3::from_array(flat).min(Vec3::ONE);
    outside.set_if_neq(OutsideLight {
        light,
        travel: -Vec2::new(east, south),
        towards: Vec3::new(east, up, south),
        direct: direct_share(&main, &bodies, cover as f32),
    });
}

/// A sun or moon giving this much light on flat ground throws half as strong a
/// shadow as a bright one: a thin crescent (a full moon overhead gives 0.2).
const FAINT: f32 = 0.02;

/// How much of all the bodies' light on flat ground comes straight from
/// `one` under this much cloud, by channel, 0 to 1; a faint one's fades.
pub(super) fn direct_share(one: &BodyNow, all: &[BodyNow], cover: f32) -> Vec3 {
    let whole = flat_light(all);
    let own = flat_light(std::slice::from_ref(one));
    let share = std::array::from_fn(|i| match whole[i] > 0.0 {
        true => (own[i] / whole[i]) as f32,
        false => 0.0,
    });
    let strongest = one.flat_light() as f32;
    let seen = strongest / (strongest + FAINT);
    Vec3::from_array(share) * seen * (1.0 - cover.clamp(0.0, 1.0))
}

/// What isn't baked into meshes' colours follows the light: remembered open
/// ground, which would otherwise be brighter than what is in sight at night, and
/// plants. Remembered places are darker still with Remembered
/// Places set to Dim.
#[allow(clippy::type_complexity)]
pub(in crate::dungeon_map) fn tint_outside(
    preferences: Res<Preferences>,
    outside: Res<OutsideLight>,
    lightning: Res<Lightning>,
    surfaces: Res<SurfaceMaterials>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    herbs: Res<HerbMaterials>,
    mut dimmed: Local<f32>,
) {
    let dim = memory_dim(preferences.graphics.remembered);
    let flashed = outside.is_changed() || lightning.is_changed();
    if !flashed && !(preferences.is_changed() && *dimmed != dim) {
        return;
    }
    *dimmed = dim;
    let lit = outside.lit_in(lightning.0);
    let tint = |material: &mut StandardMaterial, by: Vec3| {
        let alpha = material.base_color.alpha();
        material.base_color = Color::linear_rgba(by.x, by.y, by.z, alpha);
    };
    for surface in Surface::ALL {
        let outside = surface.is_town() || matches!(surface, Surface::Ground | Surface::TownBlend);
        let by = if outside { lit.max_element() } else { 1.0 };
        if let Some(mut material) = materials.get_mut(&surfaces.memory[surface.index()]) {
            tint(&mut material.base, Vec3::splat(by * dim));
        }
    }
    if let Some(mut material) = materials.get_mut(&herbs.fill) {
        tint(&mut material.base, lit);
    }
}

/// Tokens have more ambient light with the player out in the open or in a town,
/// following the light there, and the usual dim fill otherwise; with Brightness,
/// at least that share of what full daylight gives.
pub(in crate::dungeon_map) fn token_ambient(
    preferences: Res<Preferences>,
    outside: Res<OutsideLight>,
    lightning: Res<Lightning>,
    dungeon: Res<CurrentDungeon>,
    player: Single<&MapPosition, With<Player>>,
    ambient: Option<ResMut<GlobalAmbientLight>>,
) {
    let Some(mut ambient) = ambient else {
        return;
    };
    let open = dungeon.is_town() || dungeon.level.cell(player.x, player.y).is_outside();
    let light = outside.in_flash(lightning.0);
    let strongest = light.max_element();
    let (brightness, tint) = if open && strongest > 0.0 {
        let extra = (OPEN_AMBIENT_BRIGHTNESS - TOKEN_AMBIENT_BRIGHTNESS) * strongest;
        (TOKEN_AMBIENT_BRIGHTNESS + extra, light / strongest)
    } else {
        (TOKEN_AMBIENT_BRIGHTNESS, Vec3::ONE)
    };
    let brightness = brightness.max(OPEN_AMBIENT_BRIGHTNESS * preferences.graphics.least_light());
    let color = Color::linear_rgb(tint.x, tint.y, tint.z);
    if ambient.brightness != brightness || ambient.color != color {
        ambient.brightness = brightness;
        ambient.color = color;
    }
}
