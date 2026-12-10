//! Poly Haven's textures (`assets/textures/`, made by `cargo xtask textures`):
//! a colour picture with its occlusion in, and a normal map, each repeated
//! across surfaces, sampled smoothly with mipmaps built here once loaded
//! (`build_mips`), as Bevy builds none for JPEGs.

mod mips;

use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
};
use bevy::prelude::*;

pub(super) use mips::{MipQueue, build_mips};

/// A texture, by its file name in `assets/textures/`, and how many cells one
/// repeat of it covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Texture {
    pub name: &'static str,
    pub cells: f32,
}

/// A texture's pictures, loading or loaded.
#[derive(Clone, Debug)]
pub(super) struct Loaded {
    pub(super) colour: Handle<Image>,
    pub(super) relief: Handle<Image>,
}

impl Texture {
    pub fn colour_path(self) -> String {
        format!("textures/{}.jpg", self.name)
    }

    pub fn relief_path(self) -> String {
        format!("textures/{}_n.jpg", self.name)
    }

    /// Loads both pictures (the colours as sRGB, the normal map as plain
    /// numbers), queuing them for mipmaps.
    pub(super) fn load(self, asset_server: &AssetServer, queue: &mut MipQueue) -> Loaded {
        let load = |path: String, srgb: bool| {
            asset_server
                .load_builder()
                .with_settings(move |settings: &mut ImageLoaderSettings| {
                    settings.is_srgb = srgb;
                    settings.sampler = ImageSampler::Descriptor(repeating());
                })
                .load(path)
        };
        let loaded = Loaded {
            colour: load(self.colour_path(), true),
            relief: load(self.relief_path(), false),
        };
        queue.add(&loaded.colour);
        queue.add(&loaded.relief);
        loaded
    }
}

/// Smooth, repeating, with mipmaps and some anisotropy for floors seen at a
/// slant.
pub(super) fn repeating() -> ImageSamplerDescriptor {
    ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    }
}
