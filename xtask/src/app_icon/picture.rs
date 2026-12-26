//! Reading, shrinking and writing the icon's pictures.

use std::io::Cursor;
use std::path::Path;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{DynamicImage, RgbaImage, imageops};

/// The finished picture `<name>-<size>.png` in `folder`, `size` pixels square.
pub(super) fn read(folder: &Path, name: &str, size: u32) -> Result<RgbaImage, String> {
    let path = folder.join(format!("{name}-{size}.png"));
    let picture = image::open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .into_rgba8();
    if picture.dimensions() != (size, size) {
        return Err(format!("{}: not {size} pixels square", path.display()));
    }
    Ok(picture)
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
