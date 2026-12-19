//! The outside ground's textures as one array the shader picks from by
//! layer: every kind's colours (`GroundKind::ALL` order), then every kind's
//! normal map. Built once all have loaded with their mipmaps, then given to
//! the ground's materials.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
};

use super::GroundKind;
use crate::dungeon_map::sight_lines::SurfaceMaterial;
use crate::dungeon_map::textures::{Loaded, MipQueue, repeating};
use crate::dungeon_map::{CELL_SIZE, SurfaceMaterials, mesh::Surface};

/// The kinds' textures while they load, then the array made from them.
#[derive(Resource, Default)]
pub struct GroundLayers {
    loading: Vec<Loaded>,
    made: Option<Handle<Image>>,
}

impl GroundLayers {
    /// Starts every kind's textures loading.
    pub fn load(asset_server: &AssetServer, queue: &mut MipQueue) -> Self {
        let loading = GroundKind::ALL.map(|kind| kind.texture().load(asset_server, queue));
        Self {
            loading: loading.into(),
            made: None,
        }
    }
}

/// Once every texture has loaded with its mipmaps: the array, given to the
/// ground's materials (in sight, remembered, stairs in the way).
pub(in crate::dungeon_map) fn make_ground_layers(
    mut layers: ResMut<GroundLayers>,
    surfaces: Option<Res<SurfaceMaterials>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
) {
    let Some(surfaces) = surfaces else {
        return;
    };
    if layers.made.is_none() {
        let colours = layers.loading.iter().map(|loaded| &loaded.colour);
        let reliefs = layers.loading.iter().map(|loaded| &loaded.relief);
        let all: Vec<&Image> = colours
            .chain(reliefs)
            .filter_map(|handle| images.get(handle))
            .filter(|image| image.texture_descriptor.mip_level_count > 1)
            .collect();
        if all.len() < GroundKind::ALL.len() * 2 {
            return;
        }
        let Some(array) = stacked(&all) else {
            error!("the outside ground's textures differ in size");
            layers.loading.clear();
            return;
        };
        layers.made = Some(images.add(array));
        // Their copies in the array are all that is needed now.
        layers.loading.clear();
    }
    let Some(made) = layers.made.clone() else {
        return;
    };
    let repeats = GroundKind::ALL.map(|kind| kind.texture().cells * CELL_SIZE);
    let Some(levels) = images
        .get(&made)
        .map(|array| array.texture_descriptor.mip_level_count)
    else {
        return;
    };
    for handle in surfaces.ground() {
        let given = materials
            .get(handle)
            .is_some_and(|material| material.extension.has_ground_layers());
        if !given && let Some(mut material) = materials.get_mut(handle) {
            material
                .extension
                .set_ground_layers(made.clone(), repeats, levels);
        }
    }
}

/// Pictures of one size and level count, each with its mipmaps, stacked into
/// an sRGB array (the normal maps are undone in the shader). `None` if they
/// differ.
fn stacked(pictures: &[&Image]) -> Option<Image> {
    let first = &pictures.first()?.texture_descriptor;
    let alike = pictures.iter().all(|picture| {
        let descriptor = &picture.texture_descriptor;
        descriptor.size == first.size && descriptor.mip_level_count == first.mip_level_count
    });
    if !alike {
        return None;
    }
    let mut data = Vec::new();
    for picture in pictures {
        data.extend_from_slice(picture.data.as_deref()?);
    }
    let mut array = Image::default();
    array.texture_descriptor.size = Extent3d {
        depth_or_array_layers: pictures.len() as u32,
        ..first.size
    };
    array.texture_descriptor.dimension = TextureDimension::D2;
    array.texture_descriptor.format = TextureFormat::Rgba8UnormSrgb;
    array.texture_descriptor.mip_level_count = first.mip_level_count;
    array.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    array.sampler = ImageSampler::Descriptor(repeating());
    array.asset_usage = RenderAssetUsages::RENDER_WORLD;
    array.data = Some(data);
    Some(array)
}

impl SurfaceMaterials {
    /// The outside ground's materials.
    pub(in crate::dungeon_map) fn ground(&self) -> [&Handle<SurfaceMaterial>; 3] {
        let ground = Surface::Ground.index();
        [
            &self.solid[ground],
            &self.memory[ground],
            &self.stairs_through[ground],
        ]
    }
}
