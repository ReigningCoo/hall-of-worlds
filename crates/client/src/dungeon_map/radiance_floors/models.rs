//! Creatures' models and bags on the ground lit by radiance cascades
//! (radiance cascades plan PR 4): every `ModelMaterial` is given radiance's
//! textures while it lights the level, and where they lie goes into one small
//! picture they all read (`place`), so only that changes as the view moves.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::{MaskArea, OutdoorPicture};
use crate::common::{CurrentDungeon, ModelMaterial, ModelRadiance, RadianceLight, RadianceLit};

/// Texels in the place picture: radiance's area, the outdoor picture's place
/// and cascade 0's tile, the gain and least light (`model_light.wesl`).
const PLACE_TEXELS: u32 = 3;

/// The place picture models read, made once.
#[derive(Resource, Default)]
pub(super) struct ModelPlace(Option<Handle<Image>>);

/// Gives every model's material radiance's textures (or takes them away),
/// new ones as they come, and keeps the place picture up to date.
pub(super) fn follow_models(
    (light, dungeon): (Res<RadianceLight>, Res<CurrentDungeon>),
    (area, outdoor): (Res<MaskArea>, Res<OutdoorPicture>),
    mut place: ResMut<ModelPlace>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ModelMaterial>>,
) {
    let wanted = super::wanted(&light, &dungeon);
    let given = match (&wanted, &outdoor.0, area.0) {
        (Some(lit), Some((picture, picture_at)), Some((low, high))) => {
            let handle = place
                .0
                .get_or_insert_with(|| images.add(place_picture()))
                .clone();
            let data = place_data(lit, (low, high), *picture_at);
            if let Some(mut image) = images.get_mut(&handle)
                && image.data.as_deref() != Some(&data[..])
            {
                image.data = Some(data);
            }
            Some(ModelRadiance {
                place: handle,
                light: lit.light.clone(),
                rays: lit.rays.clone(),
                outdoor: picture.clone(),
            })
        }
        _ => None,
    };
    let ids: Vec<_> = materials.ids().collect();
    for id in ids {
        let stale = materials
            .get(id)
            .is_some_and(|material| material.extension.radiance() != given);
        if stale && let Some(mut material) = materials.get_mut(id) {
            material.extension.set_radiance(given.as_ref());
        }
    }
}

/// The place picture's texels, four `f32`s each.
fn place_data(lit: &RadianceLit, (low, high): (Vec2, Vec2), outdoor_at: Vec2) -> Vec<u8> {
    let per_unit = Vec2::ONE / (high - low).max(Vec2::splat(1.0));
    let texels = [
        [low.x, low.y, per_unit.x, per_unit.y],
        [
            outdoor_at.x,
            outdoor_at.y,
            lit.tile.x as f32,
            lit.tile.y as f32,
        ],
        [lit.gain, lit.least, 0.0, 0.0],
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
