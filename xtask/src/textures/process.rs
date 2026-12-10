//! Making a texture's two pictures: its colours with the occlusion multiplied
//! in (and any tint), and its normal map, both shrunk to the size listed.

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{GrayImage, RgbImage};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use super::Entry;
use super::fetch::Maps;

/// JPEG quality: the colours' and the normal map's (higher, as its
/// blockiness shows as bumps).
const COLOUR_QUALITY: u8 = 85;
const NORMAL_QUALITY: u8 = 90;

/// Writes `<name>.jpg` and `<name>_n.jpg` into `out`.
pub fn write(entry: &Entry, maps: &Maps, out: &Path) -> Result<(), String> {
    let mut colour = read(&maps.diffuse)?.to_rgb8();
    if let Some(path) = &maps.occlusion {
        let occlusion = read(path)?.to_luma8();
        multiply(&mut colour, &occlusion);
    }
    if let Some(tint) = entry.tint {
        tinted(&mut colour, tint);
    }
    let size = entry.size;
    let colour = image::imageops::resize(&colour, size, size, FilterType::Lanczos3);
    let normal = read(&maps.normal)?.to_rgb8();
    let normal = image::imageops::resize(&normal, size, size, FilterType::Triangle);
    let name = entry.name();
    save(&colour, &out.join(format!("{name}.jpg")), COLOUR_QUALITY)?;
    save(&normal, &out.join(format!("{name}_n.jpg")), NORMAL_QUALITY)
}

fn read(path: &Path) -> Result<image::DynamicImage, String> {
    image::open(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The occlusion multiplied in, scaled to the colours if its size differs.
fn multiply(colour: &mut RgbImage, occlusion: &GrayImage) {
    let (width, height) = colour.dimensions();
    let occlusion = if occlusion.dimensions() == (width, height) {
        occlusion.clone()
    } else {
        image::imageops::resize(occlusion, width, height, FilterType::Triangle)
    };
    for (pixel, shade) in colour.pixels_mut().zip(occlusion.pixels()) {
        for channel in &mut pixel.0 {
            *channel = (u16::from(*channel) * u16::from(shade.0[0]) / 255) as u8;
        }
    }
}

fn tinted(colour: &mut RgbImage, (r, g, b): (f32, f32, f32)) {
    for pixel in colour.pixels_mut() {
        for (channel, by) in pixel.0.iter_mut().zip([r, g, b]) {
            *channel = (f32::from(*channel) * by).round().clamp(0.0, 255.0) as u8;
        }
    }
}

fn save(picture: &RgbImage, path: &Path, quality: u8) -> Result<(), String> {
    let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    JpegEncoder::new_with_quality(BufWriter::new(file), quality)
        .encode_image(picture)
        .map_err(|e| format!("{}: {e}", path.display()))
}
