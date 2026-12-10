//! Giving the scene's materials their pictures: a theme's textures (with
//! their normal maps and repeat) or a pixel-art tile, for every copy of a
//! surface (in sight, remembered, stairs in the way, see-through walls).

use bevy::prelude::*;
use shared::protocol::LevelKind;
use shared::rng::Seed;

use super::mesh::Surface;
use super::sight_lines::SurfaceMaterial;
use super::textures::MipQueue;
use super::theme::{Dressing, Picture};
use super::{CELL_SIZE, SurfaceMaterials, load_tile};
use crate::common::MapPosition;

/// What the surface is given.
struct Given {
    colour: Handle<Image>,
    repeat: f32,
    relief: Option<Handle<Image>>,
}

/// Gives every material its picture from `dressing`; with `tiles` false,
/// those drawn with a tile are left as they are (they are the same in every
/// theme). The outside ground's are `outdoor_ground`'s; liquids have none.
pub(super) fn dress(
    surfaces: &SurfaceMaterials,
    materials: &mut Assets<SurfaceMaterial>,
    dressing: Dressing,
    tiles: bool,
    asset_server: &AssetServer,
    queue: &mut MipQueue,
) {
    for (index, &surface) in Surface::ALL.iter().enumerate() {
        let picture = dressing.picture(surface);
        let own = matches!(picture, Picture::Ground | Picture::Liquid);
        if own || (!tiles && matches!(picture, Picture::Tile(_))) {
            continue;
        }
        let given = give(picture, surface, asset_server, queue);
        let copies = [
            &surfaces.solid[index],
            &surfaces.memory[index],
            &surfaces.stairs_through[index],
        ];
        for handle in copies {
            apply(materials, handle, &given);
        }
    }
    let wall = give(
        dressing.picture(Surface::Wall),
        Surface::Wall,
        asset_server,
        queue,
    );
    apply(materials, &surfaces.see_through, &wall);
}

fn give(
    picture: Picture,
    surface: Surface,
    asset_server: &AssetServer,
    queue: &mut MipQueue,
) -> Given {
    match picture {
        Picture::Ground => unreachable!("the ground is outdoor_ground's"),
        Picture::Liquid => unreachable!("liquids have no picture"),
        Picture::Tile(path) => Given {
            colour: load_tile(asset_server, path),
            repeat: 0.0,
            relief: None,
        },
        Picture::Texture(texture) => {
            let loaded = texture.load(asset_server, queue);
            Given {
                colour: loaded.colour,
                repeat: if world_coordinates(surface) {
                    texture.cells * CELL_SIZE
                } else {
                    0.0
                },
                relief: Some(loaded.relief),
            }
        }
    }
}

/// Floors and walls take their picture coordinates from where they are, so
/// cells join without seams; door leaves swing, and timber keeps its planks
/// running along each piece (and ropes one colour), so both keep the mesh's.
/// A town's made surfaces join across cells and buildings like floors.
fn world_coordinates(surface: Surface) -> bool {
    matches!(
        surface,
        Surface::Floor | Surface::Wall | Surface::WallBlend | Surface::Built(_)
    )
}

fn apply(materials: &mut Assets<SurfaceMaterial>, handle: &Handle<SurfaceMaterial>, given: &Given) {
    let Some(material) = materials.get(handle) else {
        return;
    };
    let same = material.base.base_color_texture.as_ref() == Some(&given.colour);
    if same {
        return;
    }
    if let Some(mut material) = materials.get_mut(handle) {
        material.base.base_color_texture = Some(given.colour.clone());
        material
            .extension
            .set_picture(given.repeat, given.relief.clone());
    }
}

/// The seed a site's textures are picked by: where it is on the world map (the
/// Hall by where the player came in), so each site keeps its look.
pub(super) fn site_seed(kind: Option<LevelKind>, place: MapPosition) -> Seed {
    let seed = Seed::new(0x7e47_0e5e_d0c5_17e5);
    match kind {
        Some(LevelKind::Hall { origin }) => Seed::new(seed.derive("hall").at(&[origin])),
        Some(LevelKind::Inn) => seed.derive("inn"),
        _ => Seed::new(seed.derive("site").at(&[place.x, place.y])),
    }
}
