//! The picture on the Chat button: a speech bubble with its tail at the bottom
//! left, drawn here in the Character button's ink so there is no file to ship.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const SIZE: usize = 32;
const INK_BYTES: [u8; 4] = [60, 40, 20, 255];

pub(super) fn chat_icon() -> Image {
    let mut bytes = vec![0; SIZE * SIZE * 4];
    for y in 0..SIZE {
        for x in 0..SIZE {
            if inked(x as f32 + 0.5, y as f32 + 0.5) {
                bytes[(y * SIZE + x) * 4..][..4].copy_from_slice(&INK_BYTES);
            }
        }
    }
    Image::new(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Whether a point is on the bubble's outline, its tail, or one of the three
/// dots inside it.
fn inked(across: f32, down: f32) -> bool {
    // An oval from 3 to 29 across and 4 to 22 down.
    let (dx, dy) = ((across - 16.0) / 13.0, (down - 13.0) / 9.0);
    let reach = (dx * dx + dy * dy).sqrt();
    let ring = (0.8..=1.0).contains(&reach);
    // The tail: a wedge from under the bubble's left down to (6, 29).
    let tail = (20.0..29.0).contains(&down) && {
        let along = (down - 20.0) / 9.0;
        let left = 10.0 - along * 4.0;
        let right = 15.0 - along * 9.0;
        (left..=right.max(left + 1.5)).contains(&across)
    };
    let dot = [10.0, 16.0, 22.0].iter().any(|&x| {
        let (ax, ay) = (across - x, down - 13.0);
        ax * ax + ay * ay <= 4.0
    });
    ring || (tail && reach >= 0.8) || dot
}
