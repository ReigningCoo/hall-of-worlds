//! A beast people's or a reptile's scales, coat or feathers, suggested by how light
//! each triangle of its skin is: darkest along the back, palest down the front and under the tail and jaw, and
//! no two scales quite alike. Shares of the skin's own colour, so one piece as before.

use bevy::prelude::*;
use shared::body::{Layout, People};

use super::{Shaped, is_fish, is_snake, skin};

/// How dark the back is, and how much one triangle differs from the next.
struct Hide {
    back: f32,
    mottled: f32,
}

fn of(layout: &Layout) -> Option<Hide> {
    match layout.parts.people {
        People::Kobold | People::Lizardfolk => Some(Hide {
            back: 0.7,
            mottled: 0.1,
        }),
        People::Minotaur => Some(Hide {
            back: 0.78,
            mottled: 0.0,
        }),
        People::Birdfolk => Some(Hide {
            back: 0.88,
            mottled: 0.045,
        }),
        _ if is_level(layout) => Some(Hide {
            back: 0.87,
            mottled: 0.06,
        }),
        _ => None,
    }
}

/// Whether it lies level, its back above rather than behind.
fn is_level(layout: &Layout) -> bool {
    skin::is_reptile(layout) || is_snake(layout) || is_fish(layout)
}

/// Shades a skin that has no colours of its own.
pub(in crate::item_art) fn shaded(layout: &Layout, mut skin: Shaped) -> Shaped {
    let Some(hide) = of(layout).filter(|_| skin.colours.is_empty()) else {
        return skin;
    };
    let level = is_level(layout);
    skin.colours = (skin.triangles.iter())
        .map(|face @ [a, b, c]| {
            let out = (*b - *a).cross(*c - *a).normalize_or(Vec3::Z);
            // Behind and above, against in front and below; above on what lies level.
            let behind = match level {
                true => 0.5 + out.y * 0.5,
                false => (0.45 - out.z * 0.55 + out.y * 0.35).clamp(0.0, 1.0),
            };
            let light = 1.0 - (1.0 - hide.back) * behind - hide.mottled * unlike(face);
            [(light.clamp(0.0, 1.0) * 255.0) as u8; 3]
        })
        .collect();
    skin
}

/// From 0 to 1, by where a triangle is, the same on both sides of the body.
fn unlike([a, b, c]: &[Vec3; 3]) -> f32 {
    let at = (*a + *b + *c).abs().round().as_uvec3();
    let mixed = (at.x.wrapping_mul(73_856_093))
        ^ (at.y.wrapping_mul(19_349_663))
        ^ (at.z.wrapping_mul(83_492_791));
    (mixed.wrapping_mul(2_654_435_761) >> 24) as f32 / 255.0
}
