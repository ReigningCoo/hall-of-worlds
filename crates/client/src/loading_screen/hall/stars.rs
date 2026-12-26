//! The faint stars either side of the Hall on very wide windows, like those in
//! the picture's own sky: a small picture repeated.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use shared::rng::Seed;

const SIDE: u32 = 512;
const STARS: usize = 29;
/// From the faintest star to the brightest. Most are faint.
const BRIGHTNESS: std::ops::Range<f64> = 40.0..210.0;

pub(super) fn stars(images: &mut Assets<Image>) -> ImageNode {
    ImageNode::new(images.add(picture())).with_mode(NodeImageMode::Tiled {
        tile_x: true,
        tile_y: true,
        stretch_value: 1.0,
    })
}

fn picture() -> Image {
    let mut pixels = [0, 0, 0, 255].repeat((SIDE * SIDE) as usize);
    let mut rng = Seed::new(4).rng();
    for _ in 0..STARS {
        let at = rng.range_u64(0, u64::from(SIDE * SIDE)) as usize * 4;
        let bright = rng.next_f64().powi(5);
        let grey = BRIGHTNESS.start + bright * (BRIGHTNESS.end - BRIGHTNESS.start);
        pixels[at..at + 3].fill(grey as u8);
    }
    let size = Extent3d {
        width: SIDE,
        height: SIDE,
        depth_or_array_layers: 1,
    };
    let format = TextureFormat::Rgba8UnormSrgb;
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, pixels, format, usage)
}
