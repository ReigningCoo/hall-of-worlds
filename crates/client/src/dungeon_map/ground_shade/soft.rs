//! The picture a patch fades by: white, solid in its middle and gone at its
//! edge, all the way round.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// How many pixels across the picture is.
const SIDE: u32 = 64;

/// How solid a patch is `out` of the way from its dark middle to its edge.
fn falloff(out: f32) -> f32 {
    let left = 1.0 - out.clamp(0.0, 1.0).powi(2);
    left * left
}

/// The picture.
pub(super) fn picture() -> Image {
    let mut pixels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    let middle = (SIDE - 1) as f32 / 2.0;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let out = Vec2::new(x as f32 - middle, y as f32 - middle).length() / middle;
            let solid = (falloff(out) * 255.0).round() as u8;
            pixels.extend_from_slice(&[255, 255, 255, solid]);
        }
    }
    let size = Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 1,
    };
    Image::new(
        size,
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}
