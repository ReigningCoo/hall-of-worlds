//! Reading, shaping and writing the icon's pictures.

use std::io::Cursor;
use std::path::Path;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{DynamicImage, RgbaImage, imageops};

/// How finely each pixel is cut, each way, to smooth the corners' edges.
const FINE: u32 = 8;

/// The finished picture of the icon at `size` pixels square, in `folder`.
pub(super) fn read(folder: &Path, size: u32) -> Result<RgbaImage, String> {
    let path = folder.join(format!("icon-{size}.png"));
    let picture = image::open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .into_rgba8();
    if picture.dimensions() != (size, size) {
        return Err(format!("{}: not {size} pixels square", path.display()));
    }
    Ok(picture)
}

/// The picture with its corners rounded off to clear, by a sixth of its width.
pub(super) fn rounded(picture: &RgbaImage) -> RgbaImage {
    let size = picture.width();
    let mut shaped = picture.clone();
    for (x, y, pixel) in shaped.enumerate_pixels_mut() {
        let inside = (0..FINE * FINE)
            .filter(|i| is_inside(x * FINE + i % FINE, y * FINE + i / FINE, size * FINE))
            .count() as u32;
        pixel.0[3] = (u32::from(pixel.0[3]) * inside / (FINE * FINE)) as u8;
    }
    shaped
}

/// Whether a point is inside a rounded square `side` wide. Whole numbers only,
/// so every computer makes the same picture: lengths are doubled, to measure
/// from the point's middle.
fn is_inside(x: u32, y: u32, side: u32) -> bool {
    let radius = i64::from(side) / 3;
    let past = |at: u32| {
        let middle = i64::from(at) * 2 + 1;
        // How far beyond the middle of the nearest corner's circle.
        (radius - middle)
            .max(middle - (i64::from(side) * 2 - radius))
            .max(0)
    };
    past(x).pow(2) + past(y).pow(2) <= radius.pow(2)
}

/// The picture made smaller.
pub(super) fn shrunk(picture: &RgbaImage, size: u32) -> RgbaImage {
    imageops::resize(picture, size, size, imageops::FilterType::Lanczos3)
}

/// The picture as a PNG file, without its alpha channel if nothing is clear.
pub(super) fn png(picture: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut picture = DynamicImage::ImageRgba8(picture.clone());
    if picture
        .as_rgba8()
        .is_some_and(|p| p.pixels().all(|p| p.0[3] == 255))
    {
        picture = DynamicImage::ImageRgb8(picture.into_rgb8());
    }
    let mut file = Cursor::new(Vec::new());
    let encoder =
        PngEncoder::new_with_quality(&mut file, CompressionType::Best, FilterType::Adaptive);
    picture
        .write_with_encoder(encoder)
        .map_err(|e| e.to_string())?;
    Ok(file.into_inner())
}
