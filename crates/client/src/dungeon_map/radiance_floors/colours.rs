//! Each wall's own colour for radiance's bounces (radiance cascades plan
//! PR 6): what a wall is drawn with (the level's walls, a town building's
//! or a wall round a site), and that surface's colour, its picture's average
//! (the smallest mipmap) times its material's colour. Nothing here reads the
//! cell light.

use bevy::prelude::*;
use shared::dungeon::Level;
use shared::site::{BuildingLook, WallLook};

use super::super::SurfaceMaterials;
use super::super::mesh::{Built, Surface};
use super::super::sight_lines::SurfaceMaterial;

/// The surfaces' colours (linear RGB) in `Surface::ALL` order, once their
/// pictures have loaded.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct SurfaceColours(Vec<Option<Vec3>>);

impl SurfaceColours {
    /// The colour of the wall at cell `(x, y)`, if its picture has loaded.
    pub fn wall_at(
        &self,
        level: &Level,
        (buildings, walls): (&[BuildingLook], &[WallLook]),
        cell: (i64, i64),
    ) -> Option<Vec3> {
        let surface = wall_surface(level, (buildings, walls), cell);
        self.0.get(surface.index()).copied().flatten()
    }
}

/// What the wall at `(x, y)` is drawn with: a wall round a site's, a town
/// building's (the building of the cell or of one beside it), else the
/// level's own.
fn wall_surface(
    level: &Level,
    (buildings, walls): (&[BuildingLook], &[WallLook]),
    (x, y): (i64, i64),
) -> Surface {
    if let Some(wall) = walls.iter().find(|wall| wall.has(x, y)) {
        return Surface::Built(Built::of_rampart(wall.material));
    }
    let near = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
    let building = near.iter().find_map(|(dx, dy)| {
        let room = level.room(x + dx, y + dy)?;
        buildings.iter().find(|building| building.id == room.0)
    });
    match building {
        Some(building) => Surface::Built(Built::of_walls(building.walls)),
        None => Surface::Wall,
    }
}

/// Keeps the colours up to date as pictures load or change.
pub(super) fn follow_colours(
    surfaces: Option<Res<SurfaceMaterials>>,
    materials: Res<Assets<SurfaceMaterial>>,
    images: Res<Assets<Image>>,
    mut colours: ResMut<SurfaceColours>,
) {
    let Some(surfaces) = surfaces else {
        return;
    };
    let found = surfaces
        .solid
        .iter()
        .map(|handle| {
            let material = materials.get(handle)?;
            let picture = images.get(material.base.base_color_texture.as_ref()?)?;
            let tint = material.base.base_color.to_linear();
            Some(average(picture)? * Vec3::new(tint.red, tint.green, tint.blue))
        })
        .collect();
    colours.set_if_neq(SurfaceColours(found));
}

/// A picture's average colour (linear RGB): its 1 × 1 mipmap, the last four
/// bytes of an 8-bit RGBA picture with every level (`textures::with_mips`).
fn average(picture: &Image) -> Option<Vec3> {
    let srgb = match picture.texture_descriptor.format {
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb => true,
        bevy::render::render_resource::TextureFormat::Rgba8Unorm => false,
        _ => return None,
    };
    let (width, height) = (picture.width(), picture.height());
    let levels = picture.texture_descriptor.mip_level_count;
    let whole = 32 - width.max(height).max(1).leading_zeros();
    if levels < whole {
        return None;
    }
    let data = picture.data.as_ref()?;
    let last = data.get(data.len().checked_sub(4)?..)?;
    let channel = |byte: u8| f32::from(byte) / 255.0;
    let colour = Vec3::new(channel(last[0]), channel(last[1]), channel(last[2]));
    Some(if srgb {
        let linear = Color::srgb(colour.x, colour.y, colour.z).to_linear();
        Vec3::new(linear.red, linear.green, linear.blue)
    } else {
        colour
    })
}
