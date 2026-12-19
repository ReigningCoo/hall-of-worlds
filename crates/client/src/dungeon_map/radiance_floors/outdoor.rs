//! On Radiance, the lit faces' vertex colours keep only their own tint and
//! shading, and the outside's light (daylight, moonlight, what spills in,
//! windows' glow) goes to the shader as a picture of the level's grid
//! corners: it adds radiance's lamps and fires to that, as radiance doesn't
//! have the outside's light yet (radiance cascades plan PR 5).

use bevy::asset::RenderAssetUsages;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use shared::dungeon::Level;

use super::super::CELL_SIZE;
use super::super::drawn::{cell_centre, cell_of};
use super::super::mesh::{LightGrid, with_ambient};
use super::LIT;
use crate::common::DrawOrigin;

/// The outside's light at each grid corner of the level shown, on top of
/// the ambient, as an `Rgba32Float` picture a texel a corner (the level's
/// north-west corner first), and where that first corner is drawn (world `x`
/// and `z`). `None` off Radiance.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct OutdoorPicture(pub Option<(Handle<Image>, Vec2)>);

/// Divides each lit vertex's colour by `all` the light at its grid corner, as
/// it was built (`corner_light`; walls blend their corners, which this
/// follows closely enough), leaving its tint and shading.
pub(in crate::dungeon_map) fn leave_tint(
    solid: &mut [Mesh],
    (level, origin): (&Level, DrawOrigin),
    all: &LightGrid,
) {
    for (surface, takes) in LIT {
        let Some(mesh) = solid.get_mut(surface.index()) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(places)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        let lights: Vec<Option<Vec3>> = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
            Some(VertexAttributeValues::Float32x3(normals)) => places
                .iter()
                .zip(normals)
                .map(|(place, normal)| {
                    let at = Vec3::from_array(*place);
                    let taken = takes.takes(Vec3::from_array(*normal));
                    taken.then(|| light_at(all, (level, origin), at))
                })
                .collect(),
            _ => continue,
        };
        let Some(VertexAttributeValues::Float32x4(colours)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        else {
            continue;
        };
        for (colour, light) in colours.iter_mut().zip(lights) {
            if let Some(light) = light {
                for (channel, by) in colour.iter_mut().zip(light.to_array()) {
                    *channel /= by;
                }
            }
        }
    }
}

/// The light on top of the ambient at a vertex's grid corner, as
/// `corner_light` reads it when the mesh is built.
fn light_at(grid: &LightGrid, (level, origin): (&Level, DrawOrigin), at: Vec3) -> Vec3 {
    let corner = cell_of(origin, at + Vec3::new(0.5, 0.0, 0.5) * CELL_SIZE);
    corner_at(grid, level, corner)
}

/// The light at a grid corner on top of the ambient: the open cells round
/// it, or the cell south-east of it.
fn corner_at(grid: &LightGrid, level: &Level, (x, y): (i64, i64)) -> Vec3 {
    with_ambient(grid.corner(level, x, y).unwrap_or(grid.at(x, y)))
}

/// Puts `outdoor` into the picture, made again only when the level's size
/// changes, and says where it is drawn.
pub(super) fn paint(
    picture: &mut OutdoorPicture,
    images: &mut Assets<Image>,
    (level, origin): (&Level, DrawOrigin),
    outdoor: &LightGrid,
) {
    let (min_x, min_y, width, height) = level.bounds();
    let size = UVec2::new(width as u32 + 1, height as u32 + 1);
    let mut data = Vec::with_capacity((size.x * size.y * 16) as usize);
    for y in min_y..=min_y + height {
        for x in min_x..=min_x + width {
            let light = corner_at(outdoor, level, (x, y));
            for channel in light.extend(1.0).to_array() {
                data.extend_from_slice(&channel.to_le_bytes());
            }
        }
    }
    let first = cell_centre(origin, min_x, min_y) - Vec3::new(0.5, 0.0, 0.5) * CELL_SIZE;
    let place = Vec2::new(first.x, first.z);
    let kept = picture.0.as_ref().and_then(|(handle, _)| {
        let mut image = images.get_mut(handle)?;
        (image.size() == size).then(|| {
            if image.data.as_deref() != Some(&data[..]) {
                image.data = Some(data.clone());
            }
            handle.clone()
        })
    });
    let handle = kept.unwrap_or_else(|| images.add(new_picture(size, data)));
    let wanted = Some((handle, place));
    if picture.0 != wanted {
        picture.0 = wanted;
    }
}

/// A picture of `size` texels holding `data`, four `f32`s a texel.
fn new_picture(size: UVec2, data: Vec<u8>) -> Image {
    let extent = Extent3d {
        width: size.x,
        height: size.y,
        depth_or_array_layers: 1,
    };
    Image::new(
        extent,
        TextureDimension::D2,
        data,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::default(),
    )
}
