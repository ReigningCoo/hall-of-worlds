//! Mipmaps for loaded textures, built on the CPU by halving with a box filter:
//! Bevy builds none for JPEGs, and without them repeated pictures shimmer
//! when seen small.

use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

/// Textures still waiting to load before their mipmaps are built.
#[derive(Resource, Default)]
pub(in crate::dungeon_map) struct MipQueue(Vec<Handle<Image>>);

impl MipQueue {
    pub(in crate::dungeon_map) fn add(&mut self, image: &Handle<Image>) {
        if !self.0.contains(image) {
            self.0.push(image.clone());
        }
    }
}

/// Every frame while any wait: gives each texture that has loaded its
/// mipmaps (once: a texture that already has them is left as it is).
pub(in crate::dungeon_map) fn build_mips(
    mut queue: ResMut<MipQueue>,
    mut images: ResMut<Assets<Image>>,
) {
    if queue.0.is_empty() {
        return;
    }
    queue.0.retain(|handle| {
        let Some(image) = images.get(handle) else {
            // Not loaded yet: try again next frame.
            return true;
        };
        if image.texture_descriptor.mip_level_count == 1
            && let Some(mut image) = images.get_mut(handle)
        {
            with_mips(&mut image);
        }
        false
    });
}

/// Adds every smaller level down to one pixel to an 8-bit RGBA picture, each
/// pixel the average of the four under it (on the stored values: close
/// enough for looks). Anything else is left as it is.
pub(in crate::dungeon_map) fn with_mips(image: &mut Image) {
    let rgba = matches!(
        image.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm
    );
    if !rgba || image.texture_descriptor.mip_level_count > 1 {
        return;
    }
    let (mut width, mut height) = (image.width(), image.height());
    let Some(data) = image.data.as_mut() else {
        return;
    };
    let mut level = data.clone();
    let mut levels = 1;
    while width > 1 || height > 1 {
        let (half_width, half_height) = ((width / 2).max(1), (height / 2).max(1));
        let mut next = vec![0u8; (half_width * half_height * 4) as usize];
        for y in 0..half_height {
            for x in 0..half_width {
                let under = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| {
                    let (ux, uy) = ((2 * x + dx).min(width - 1), (2 * y + dy).min(height - 1));
                    ((uy * width + ux) * 4) as usize
                });
                let at = ((y * half_width + x) * 4) as usize;
                for channel in 0..4 {
                    let sum: u32 = under.iter().map(|&i| u32::from(level[i + channel])).sum();
                    next[at + channel] = ((sum + 2) / 4) as u8;
                }
            }
        }
        data.extend_from_slice(&next);
        level = next;
        (width, height) = (half_width, half_height);
        levels += 1;
    }
    image.texture_descriptor.mip_level_count = levels;
}

#[cfg(test)]
mod tests;
