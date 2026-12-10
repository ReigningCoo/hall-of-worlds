use super::*;
use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension};

/// A 4 × 2 picture: two black columns, two white.
fn picture() -> Image {
    let mut data = Vec::new();
    for _ in 0..2 {
        for x in 0..4 {
            let value = if x < 2 { 0 } else { 255 };
            data.extend_from_slice(&[value, value, value, 255]);
        }
    }
    Image::new(
        Extent3d {
            width: 4,
            height: 2,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Every level down to one pixel follows the picture, each the average of
/// the one above.
#[test]
fn levels_halve_down_to_one_pixel() {
    let mut image = picture();
    with_mips(&mut image);
    assert_eq!(image.texture_descriptor.mip_level_count, 3);
    let data = image.data.as_ref().unwrap();
    // 4 × 2, then 2 × 1, then 1 × 1.
    assert_eq!(data.len(), (8 + 2 + 1) * 4);
    let second = &data[32..40];
    assert_eq!(second, &[0, 0, 0, 255, 255, 255, 255, 255]);
    let last = &data[40..44];
    assert_eq!(last, &[128, 128, 128, 255]);
}

/// A picture that already has its levels is left alone.
#[test]
fn made_once() {
    let mut image = picture();
    with_mips(&mut image);
    let once = image.data.clone();
    with_mips(&mut image);
    assert_eq!(image.data, once);
}
