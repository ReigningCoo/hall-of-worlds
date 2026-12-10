//! Textures put together into one picture (and one normal map), as furniture
//! draws every wood and stone from one material: tiles in the order listed,
//! `COLUMNS` across, each with a border of itself wrapped round (`PAD` of its
//! size) so smooth sampling and mipmaps near its edge stay inside it. The
//! client's `dungeon_map::furniture::atlas` reads it by the same numbers.

use image::{Rgb, RgbImage};

use super::process::GREY_AVERAGE;

/// Tiles across.
const COLUMNS: u32 = 4;
/// A tile's border, as a share of its size.
const PAD: u32 = 8;

/// The atlas of `tiles` (each a colour picture and its normal map, all
/// `size` square).
pub fn build(tiles: &[(RgbImage, RgbImage)], size: u32) -> (RgbImage, RgbImage) {
    let pad = size / PAD;
    let cell = size + 2 * pad;
    let rows = (tiles.len() as u32).div_ceil(COLUMNS);
    // Places left over are mid grey and flat, so the whole atlas's average
    // (its colour with Floor Textures off) is as the tiles'.
    let mut colour =
        RgbImage::from_pixel(COLUMNS * cell, rows * cell, Rgb([GREY_AVERAGE as u8; 3]));
    let mut normal = RgbImage::from_pixel(COLUMNS * cell, rows * cell, Rgb([128, 128, 255]));
    for (index, (tile_colour, tile_normal)) in tiles.iter().enumerate() {
        let (column, row) = (index as u32 % COLUMNS, index as u32 / COLUMNS);
        for y in 0..cell {
            for x in 0..cell {
                // Wrapped round: every tile repeats seamlessly.
                let from = |n: u32| (n + size - pad) % size;
                let (tx, ty) = (column * cell + x, row * cell + y);
                colour.put_pixel(tx, ty, *tile_colour.get_pixel(from(x), from(y)));
                normal.put_pixel(tx, ty, *tile_normal.get_pixel(from(x), from(y)));
            }
        }
    }
    (colour, normal)
}
