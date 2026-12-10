//! The wall and floor textures for the place, its memory's look, and the
//! outside ground painted the land's colour.

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use shared::hall;
use shared::protocol::LevelKind;
use shared::surface::SurfaceSample;

use super::dress::{dress, site_seed};
use super::mesh::Surface;
use super::other_floors::has_floors_below;
use super::sight_lines::{MaskSide, SurfaceMaterial};
use super::textures::MipQueue;
use super::theme::Theme;
use super::{MEMORY_ALPHA, SurfaceMaterials};
use crate::common::{CurrentDungeon, CurrentWorld, GameClock, MapPosition, WorldReturn};
use crate::surface_style::SurfaceStyle;

/// The wall and floor textures for the place the player is in: its kind's,
/// picked by where it is.
pub(super) fn apply_theme(
    dungeon: Res<CurrentDungeon>,
    place: Res<WorldReturn>,
    asset_server: Res<AssetServer>,
    surfaces: Res<SurfaceMaterials>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut queue: ResMut<MipQueue>,
) {
    if !dungeon.is_changed() {
        return;
    }
    let kind = dungeon.info.as_ref().map(|info| info.kind);
    let dressing = Theme::of_level(kind).pick(site_seed(kind, place.0));
    dress(
        &surfaces,
        &mut materials,
        dressing,
        false,
        &asset_server,
        &mut queue,
    );
    let floor = Surface::Floor as usize;
    if let Some(mut material) = materials.get_mut(&surfaces.solid[floor]) {
        material.base.base_color = floor_tint(kind);
    }
    // Nothing in the Hall of Worlds is drawn see-through (owner): memory there
    // is solid, like a town's. Nor on a floor with floors drawn below it
    // (owner): they would show through what is remembered.
    let in_hall = matches!(kind, Some(LevelKind::Hall { .. }));
    let solid = in_hall || has_floors_below(dungeon.info.as_ref());
    for (surface, handle) in Surface::ALL.iter().zip(&surfaces.memory) {
        if let Some(mut material) = materials.get_mut(handle) {
            let (alpha, mode) = if *surface == Surface::TownBlend {
                // Fading by its corners' own opacity, solid or not.
                (1.0, AlphaMode::Blend)
            } else if solid || matches!(surface, Surface::Town | Surface::Furniture) {
                (1.0, AlphaMode::Opaque)
            } else {
                (MEMORY_ALPHA, AlphaMode::Blend)
            };
            if material.base.alpha_mode != mode || material.base.base_color.alpha() != alpha {
                material.base.alpha_mode = mode;
                material.base.base_color.set_alpha(alpha);
            }
        }
    }
    // Nothing blocks sight in the Hall, so the mask, which only reaches the
    // floor the camera shows, isn't used there: it would cut off the far end.
    let sides = [
        (&surfaces.solid, MaskSide::InSight),
        (&surfaces.stairs_through, MaskSide::InSight),
        (&surfaces.memory, MaskSide::OutOfSight),
    ];
    for (handles, side) in sides {
        for handle in handles {
            if let Some(mut material) = materials.get_mut(handle) {
                material.extension.set_side((!in_hall).then_some(side));
            }
        }
    }
}

/// The Hall of Worlds' marble takes a little of the Hall's hue where the player
/// is (`shared::hall::hue`); any other floor is as drawn.
fn floor_tint(kind: Option<LevelKind>) -> Color {
    match kind {
        Some(LevelKind::Hall { origin }) => Color::hsl(hall::hue(origin) as f32, 0.3, 0.95),
        _ => Color::WHITE,
    }
}

/// Paints the outside ground the colour of the land the site stands on (its
/// biome, or snow), once the picture has loaded and whenever that changes.
#[allow(clippy::too_many_arguments)]
pub(super) fn colour_ground(
    world: Option<Res<CurrentWorld>>,
    dungeon: Res<CurrentDungeon>,
    place: Res<WorldReturn>,
    style: Res<SurfaceStyle>,
    clock: Res<GameClock>,
    surfaces: Res<SurfaceMaterials>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut painted: Local<Option<[u8; 4]>>,
) {
    let Some(world) = world else {
        return;
    };
    let MapPosition { x, y } = place.0;
    // No jitter: it only roughens edges on the map, and here one point's would
    // paint the whole site.
    let sample = SurfaceSample {
        jitter: 0.0,
        ..world.surface.sample(x, y)
    };
    let climate = world.climate.sample(x, y, sample.height);
    let water = world.water_level(&clock);
    // The wilderness tints each cell from this (`wild_ground`).
    let colour = if dungeon.is_wilderness() {
        super::wild_ground::land_colour(&world, &style, water, place.0)
    } else {
        style.ground_colour(sample, climate, water, world.surface.floor())
    };
    if *painted == Some(colour) {
        return;
    }
    let Some(picture) = images.get(&surfaces.ground_picture) else {
        return;
    };
    // Made first: `images` can't be added to while borrowed.
    let copy = recoloured(picture, colour);
    let copy = images.add(copy);
    let ground = Surface::Ground as usize;
    for handle in [&surfaces.solid[ground], &surfaces.stairs_through[ground]] {
        if let Some(mut material) = materials.get_mut(handle) {
            material.base.base_color_texture = Some(copy.clone());
        }
    }
    *painted = Some(colour);
}

/// A copy of an 8-bit RGBA picture in one colour, keeping its detail: each
/// pixel is the colour, lighter or darker as the pixel is against the picture's
/// average (anything else is copied as it is).
pub(super) fn recoloured(image: &Image, colour: [u8; 4]) -> Image {
    let mut copy = image.clone();
    let rgba = matches!(
        image.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm
    );
    if let (true, Some(data)) = (rgba, copy.data.as_mut()) {
        let luma = |pixel: &[u8; 4]| {
            let [r, g, b] = [pixel[0], pixel[1], pixel[2]].map(f32::from);
            0.299 * r + 0.587 * g + 0.114 * b
        };
        let pixels = data.as_chunks_mut::<4>().0;
        let total: f32 = pixels.iter().map(luma).sum();
        let average = (total / pixels.len().max(1) as f32).max(1.0);
        for pixel in pixels {
            let scale = luma(pixel) / average;
            for (channel, base) in pixel[..3].iter_mut().zip(colour) {
                *channel = (f32::from(base) * scale).clamp(0.0, 255.0) as u8;
            }
        }
    }
    copy
}
