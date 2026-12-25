//! Creatures' models and bags on the ground lit by radiance cascades
//! (radiance cascades plan PR 4): every `ModelMaterial` is given radiance's
//! textures while it lights the level, and where they lie goes into one small
//! picture they all read (`place`), so only that changes as the view moves.
//! White x-rays (doors, stairs, bags behind walls) read them too, for the
//! light round the player.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::super::CELL_SIZE;
use super::{Daylight, ProbeGrid, SunShade};
use crate::common::{
    CurrentDungeon, DrawnGround, ModelMaterial, ModelRadiance, ModelsLitBy, RadianceLight,
    RadianceLit, SmoothPosition,
};
use crate::player::Player;
use crate::view3d::{XrayLight, XrayMaterial};

/// Texels in the place picture: radiance's area, the sky's light and whether
/// light is kept in 8 bits, the gain, least light and cascade 0's tile, and
/// what the sun's shadows take from the light (`model_light.wesl`), and
/// where the player is (`xray.wesl`).
const PLACE_TEXELS: u32 = 5;

/// How finely the player's place is told, in cells: the light round them
/// hardly changes over less, and the picture is written again each time.
const PLAYER_STEP: f32 = 0.25;

/// The place picture models (and the fog) read, made once.
#[derive(Resource, Default)]
pub(in crate::dungeon_map) struct ModelPlace(pub(in crate::dungeon_map) Option<Handle<Image>>);

/// Gives every model's material radiance's textures (or takes them away),
/// new ones as they come, white x-rays the same, and keeps the place picture
/// up to date.
pub(super) fn follow_models(
    (light, dungeon): (Res<RadianceLight>, Res<CurrentDungeon>),
    (grid, daylight, shade): (Res<ProbeGrid>, Res<Daylight>, Res<SunShade>),
    (ground, player): (Res<DrawnGround>, Query<&SmoothPosition, With<Player>>),
    (mut place, mut lit_by): (ResMut<ModelPlace>, ResMut<ModelsLitBy>),
    mut images: ResMut<Assets<Image>>,
    (mut materials, mut xrays): (ResMut<Assets<ModelMaterial>>, ResMut<Assets<XrayMaterial>>),
    mut sized: Local<Option<UVec2>>,
) {
    // Radiance's pictures are resized with the grid's probes: a material is
    // bound again only when it changes, so every one is marked then.
    let probes = grid.0.map(|placed| placed.probes);
    let resized = *sized != probes;
    *sized = probes;
    let wanted = super::wanted(&light, &dungeon);
    let given = match (&wanted, grid.0) {
        (Some(lit), Some(placed)) => {
            let handle = place
                .0
                .get_or_insert_with(|| images.add(place_picture()))
                .clone();
            let at = player.single().map_or(Vec2::ZERO, |position| {
                stepped(ground.origin.cells(position.x, position.y)) * CELL_SIZE
            });
            let data = place_data(lit, (placed.min, placed.max), daylight.sky, shade.0, at);
            if let Some(mut image) = images.get_mut(&handle)
                && image.data.as_deref() != Some(&data[..])
            {
                image.data = Some(data);
            }
            Some(ModelRadiance {
                place: handle,
                light: lit.light.clone(),
                rays: lit.rays.clone(),
            })
        }
        _ => None,
    };
    if resized || lit_by.0 != given {
        lit_by.0 = given.clone();
    }
    let ids: Vec<_> = materials.ids().collect();
    for id in ids {
        let stale = materials
            .get(id)
            .is_some_and(|material| resized || material.extension.radiance() != given);
        if stale && let Some(mut material) = materials.get_mut(id) {
            material.extension.set_radiance(given.as_ref());
        }
    }
    let given = given.map(|models| XrayLight {
        place: models.place,
        light: models.light,
    });
    light_xrays(&mut xrays, given.as_ref(), resized);
}

/// Gives white x-rays the light, those that haven't it, or all of them when
/// its pictures were `resized`.
fn light_xrays(xrays: &mut Assets<XrayMaterial>, given: Option<&XrayLight>, resized: bool) {
    let ids: Vec<_> = xrays
        .iter()
        .filter(|(_, xray)| xray.dims() && (resized || xray.wants_light(given)))
        .map(|(id, _)| id)
        .collect();
    for id in ids {
        if let Some(mut xray) = xrays.get_mut(id) {
            xray.set_light(given);
        }
    }
}

/// A place in cells, to the nearest `PLAYER_STEP`.
fn stepped(at: Vec2) -> Vec2 {
    (at / PLAYER_STEP).round() * PLAYER_STEP
}

/// The place picture's texels, four `f32`s each.
fn place_data(
    lit: &RadianceLit,
    (low, high): (Vec2, Vec2),
    sky: Vec3,
    shade: Vec3,
    player: Vec2,
) -> Vec<u8> {
    let per_unit = Vec2::ONE / (high - low).max(Vec2::splat(1.0));
    let (tile_x, tile_y) = (lit.tile.x as f32, lit.tile.y as f32);
    let texels = [
        [low.x, low.y, per_unit.x, per_unit.y],
        [sky.x, sky.y, sky.z, if lit.packed { 1.0 } else { 0.0 }],
        [lit.gain, lit.least, tile_x, tile_y],
        [shade.x, shade.y, shade.z, 0.0],
        [player.x, player.y, 0.0, 0.0],
    ];
    texels
        .iter()
        .flatten()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

fn place_picture() -> Image {
    let extent = Extent3d {
        width: PLACE_TEXELS,
        height: 1,
        depth_or_array_layers: 1,
    };
    Image::new(
        extent,
        TextureDimension::D2,
        vec![0; PLACE_TEXELS as usize * 16],
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    )
}
