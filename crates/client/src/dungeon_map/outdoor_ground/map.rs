//! Each cell's ground kind as a small picture the shader reads (a texel a
//! cell, its red the kind's layer), worked out again when the level, the
//! window round the player or the tide changes.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::GroundKind;
use super::land::{Land, cell_layers, ground_at};
use crate::common::{CurrentDungeon, CurrentWorld, GameClock, WorldReturn};
use crate::dungeon_map::SurfaceMaterials;
use crate::dungeon_map::sight_lines::SurfaceMaterial;
use crate::surface_style::SurfaceStyle;

/// What the land's kinds were worked out for: the level's bounds, the water
/// level and the place on the world map.
type MadeFor = ((i64, i64, i64, i64), u64, (i64, i64));

/// The ground drawn now: its map, and what it was worked out from.
#[derive(Resource, Default)]
pub struct GroundMap {
    land: Option<(Land, MadeFor)>,
    /// Each cell's layer, as last given to the materials.
    layers: Vec<u8>,
    origin: IVec2,
    size: UVec2,
    image: Option<Handle<Image>>,
}

impl GroundMap {
    /// The ground kind drawn at cell `(x, y)`, once worked out.
    pub fn kind_at(&self, x: i64, y: i64) -> Option<GroundKind> {
        let (column, row) = (x - i64::from(self.origin.x), y - i64::from(self.origin.y));
        let inside = (0..i64::from(self.size.x)).contains(&column)
            && (0..i64::from(self.size.y)).contains(&row);
        if !inside || self.image.is_none() {
            return None;
        }
        let layer = self
            .layers
            .get((row * i64::from(self.size.x) + column) as usize)?;
        GroundKind::ALL.get(usize::from(*layer)).copied()
    }
}

/// Works the map out again when anything it comes from changes, and gives it
/// to the ground's materials if it differs.
#[allow(clippy::too_many_arguments)]
pub(in crate::dungeon_map) fn work_out_ground(
    dungeon: Res<CurrentDungeon>,
    world: Option<Res<CurrentWorld>>,
    style: Res<SurfaceStyle>,
    clock: Res<GameClock>,
    place: Res<WorldReturn>,
    surfaces: Option<Res<SurfaceMaterials>>,
    mut map: ResMut<GroundMap>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let Some(surfaces) = surfaces else {
        return;
    };
    let level = &dungeon.level;
    let bounds = level.bounds();
    let water = world
        .as_ref()
        .map_or(0.0, |world| world.water_level(&clock));
    let made_for = (bounds, water.to_bits(), (place.0.x, place.0.y));
    let land_changed = map.land.as_ref().is_none_or(|(_, was)| *was != made_for);
    if land_changed {
        let land = match &world {
            Some(world) if dungeon.is_wilderness() => {
                Land::round(bounds, world.surface.width(), |point| {
                    ground_at(world, &style, water, point)
                })
            }
            Some(world) => Land::One(ground_at(world, &style, water, place.0)),
            None => Land::One(GroundKind::SparseGrass),
        };
        map.land = Some((land, made_for));
    } else if !dungeon.is_changed() && map.image.is_some() {
        return;
    }
    let Some((land, _)) = &map.land else {
        return;
    };
    let ruined = dungeon.info.as_ref().is_some_and(|info| info.ruined);
    let layers = cell_layers(level, land, &dungeon.fields, ruined);
    let (min_x, min_y, width, height) = bounds;
    let origin = IVec2::new(min_x as i32, min_y as i32);
    let size = UVec2::new(width.max(1) as u32, height.max(1) as u32);
    if map.image.is_some() && layers == map.layers && (origin, size) == (map.origin, map.size) {
        return;
    }
    let image = images.add(picture(&layers, size));
    for handle in surfaces.ground() {
        if let Some(mut material) = materials.get_mut(handle) {
            material
                .extension
                .set_ground_map(image.clone(), origin, size);
        }
    }
    map.image = Some(image);
    (map.layers, map.origin, map.size) = (layers, origin, size);
}

/// The map as a picture: a texel a cell, its red the layer.
fn picture(layers: &[u8], size: UVec2) -> Image {
    let mut data = vec![0; (size.x * size.y * 4) as usize];
    for (texel, &layer) in data.as_chunks_mut::<4>().0.iter_mut().zip(layers) {
        texel[0] = layer;
    }
    let mut image = Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}
