//! Small copies of the game's pictures, made once per size, for stamping on
//! maps. Zooming asks for many sizes, so those not in use are forgotten once
//! they add up, and pictures that are drawn rather than loaded are kept big
//! and shrunk to each.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use super::canvas::Sprite;

/// How many times bigger, at least, `Sprites::make` has pictures drawn, to
/// smooth them.
const OVERSAMPLE: u32 = 3;

/// The smallest `Sprites::make` has pictures drawn, in pixels across: each size
/// is the double of the one before, so a picture is only drawn a few times.
const SMALLEST: u32 = 64;

/// What is kept of the copies and drawn pictures before those not in use go.
const MOST_BYTES: usize = 24 * 1024 * 1024;

/// How opaque a pixel must be to have a border drawn round it.
const SOLID: u8 = 128;

/// Part of a picture: left, top, and the width and height of a square. `None`
/// is the whole picture.
pub type Part = Option<(u32, u32, u32)>;

/// Pixels, and the last redraw that used them.
struct Kept {
    sprite: Sprite,
    used: u64,
}

#[derive(Resource, Default)]
pub struct Sprites {
    /// The game's own pictures, loaded once.
    pictures: HashMap<String, Handle<Image>>,
    /// Pictures `make` had drawn, by name and size.
    drawn: HashMap<(String, u32), Kept>,
    scaled: HashMap<(String, Part, u32), Kept>,
    /// Counts the maps' redraws.
    redraw: u64,
}

impl Sprites {
    /// A map is about to be drawn again: once there is too much, forgets what
    /// the last redraw didn't use.
    pub fn start_redraw(&mut self) {
        self.tidy(MOST_BYTES);
        self.redraw += 1;
    }

    fn tidy(&mut self, most: usize) {
        let all = self.drawn.values().chain(self.scaled.values());
        if all.map(|kept| kept.sprite.pixels.len()).sum::<usize>() <= most {
            return;
        }
        let last = self.redraw;
        self.drawn.retain(|_, kept| kept.used >= last);
        self.scaled.retain(|_, kept| kept.used >= last);
    }

    /// Forgets every copy and drawn picture, for another world with pois of its
    /// own. Loaded pictures stay.
    pub fn forget(&mut self) {
        self.drawn.clear();
        self.scaled.clear();
    }

    /// Gets ready to stamp a picture at `size` pixels across. `false` while
    /// it is still loading.
    pub fn prepare(
        &mut self,
        asset_server: &AssetServer,
        images: &Assets<Image>,
        path: &str,
        part: Part,
        size: u32,
    ) -> bool {
        let key = (path.to_string(), part, size);
        if let Some(kept) = self.scaled.get_mut(&key) {
            kept.used = self.redraw;
            return true;
        }
        let handle = self
            .pictures
            .entry(path.to_string())
            .or_insert_with(|| asset_server.load(path.to_string()));
        let Some(image) = images.get(&*handle) else {
            return false;
        };
        let Some(sprite) = shrink(image, part, size) else {
            return false;
        };
        let used = self.redraw;
        self.scaled.insert(key, Kept { sprite, used });
        true
    }

    /// Gets ready to stamp a picture worked out rather than loaded: `draw` is
    /// asked for it a few times bigger (`drawn_size`), as RGBA, unless one that
    /// big is kept already.
    pub fn make(&mut self, name: &str, size: u32, draw: impl FnOnce(u32) -> Vec<u8>) {
        let used = self.redraw;
        let drawn = &mut self.drawn;
        let kept = self
            .scaled
            .entry((name.to_string(), None, size))
            .or_insert_with(|| {
                let big = drawn_size(size);
                let picture = drawn
                    .entry((name.to_string(), big))
                    .or_insert_with(|| Kept {
                        sprite: Sprite {
                            size: big,
                            pixels: draw(big),
                        },
                        used,
                    });
                picture.used = used;
                let pixels = shrink_pixels(&picture.sprite.pixels, big, (0, 0, big), size);
                let pixels = with_border(&pixels, size);
                let sprite = Sprite { size, pixels };
                Kept { sprite, used }
            });
        kept.used = used;
    }

    /// A sprite `prepare` or `make` has made.
    pub fn get(&self, path: &str, part: Part, size: u32) -> Option<&Sprite> {
        let kept = self.scaled.get(&(path.to_string(), part, size))?;
        Some(&kept.sprite)
    }
}

/// How big a picture stamped at `size` is drawn before it is shrunk.
fn drawn_size(size: u32) -> u32 {
    (size * OVERSAMPLE).next_power_of_two().max(SMALLEST)
}

/// A square RGBA picture with a solid black line round what shows in it: each
/// clear pixel touching a solid one, diagonally too.
fn with_border(pixels: &[u8], size: u32) -> Vec<u8> {
    let size = size as i64;
    let solid = |x: i64, y: i64| {
        (0..size).contains(&x)
            && (0..size).contains(&y)
            && pixels[((y * size + x) * 4 + 3) as usize] >= SOLID
    };
    let mut bordered = pixels.to_vec();
    for y in 0..size {
        for x in 0..size {
            let touching = (-1..=1).any(|dy| (-1..=1).any(|dx| solid(x + dx, y + dy)));
            if touching && !solid(x, y) {
                let at = ((y * size + x) * 4) as usize;
                bordered[at..at + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }
    }
    bordered
}

/// A picture scaled to `size` by averaging what falls in each new pixel.
fn shrink(image: &Image, part: Part, size: u32) -> Option<Sprite> {
    if !matches!(
        image.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm
    ) {
        return None;
    }
    let data = image.data.as_ref()?;
    let (width, height) = (image.width(), image.height());
    let (left, top, side) = part.unwrap_or((0, 0, width.min(height)));
    Some(Sprite {
        size,
        pixels: shrink_pixels(data, width, (left, top, side), size),
    })
}

fn shrink_pixels(
    data: &[u8],
    width: u32,
    (left, top, side): (u32, u32, u32),
    size: u32,
) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    let range = |at: u32| {
        let from = at * side / size;
        from..((at + 1) * side / size).max(from + 1)
    };
    for y in 0..size {
        for x in 0..size {
            // Weighted by alpha, so a see-through pixel's colour doesn't bleed.
            let (mut red, mut green, mut blue, mut alpha, mut count) = (0, 0, 0, 0, 0);
            for source_y in range(y) {
                for source_x in range(x) {
                    let at = (((top + source_y) * width + left + source_x) * 4) as usize;
                    let weight = u32::from(data[at + 3]);
                    red += u32::from(data[at]) * weight;
                    green += u32::from(data[at + 1]) * weight;
                    blue += u32::from(data[at + 2]) * weight;
                    alpha += weight;
                    count += 1;
                }
            }
            let colour = |total: u32| total.checked_div(alpha).unwrap_or(0) as u8;
            pixels.extend([
                colour(red),
                colour(green),
                colour(blue),
                (alpha / count) as u8,
            ]);
        }
    }
    pixels
}

#[cfg(test)]
mod tests;
