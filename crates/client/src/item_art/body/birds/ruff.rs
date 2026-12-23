//! A vulture's ruff: pale downy feathers standing out in a ring where its bare neck
//! leaves its shoulders.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::Layout;

use super::super::{Shaped, loft, skin};
use super::kinds::Kind;

/// Corners round it, every other one the end of a tuft.
const ROUND: usize = 16;
/// How far up the neck each ring of it is and how thick, in the neck's thickness.
const RINGS: [(f32, f32); 4] = [(0.42, 1.6), (0.52, 2.9), (0.65, 2.6), (0.74, 0.8)];

pub(super) fn build(details: &mut Shaped, layout: &Layout) {
    let Some(colour) = Kind::of(layout).ruff else {
        return;
    };
    let thick = layout.neck.radius as f32;
    let rings: Vec<Vec<Vec3>> = (RINGS.iter().enumerate())
        .map(|(ring, (share, wide))| {
            let (at, along) = skin::bird_neck(layout, *share);
            let deep = Vec3::X.cross(along).normalize_or(Vec3::Z);
            (0..ROUND)
                .map(|corner| {
                    let (sin, cos) = (corner as f32 / ROUND as f32 * TAU).sin_cos();
                    // Tufts end over the neck, ragged.
                    let tuft = if ring == 2 && corner % 2 == 1 {
                        0.78
                    } else {
                        1.0
                    };
                    at + (Vec3::X * cos + deep * sin) * wide * thick * tuft
                })
                .collect()
        })
        .collect();
    let mut feathers = Vec::new();
    loft(&mut feathers, &rings);
    details.add_smooth(feathers);
    details.paint(colour);
}
