//! A tortoise's shell (`shared::body::Coat::Shell`): a dome over the trunk, wider than
//! it at the rim and flat underneath, rising highest over the middle of the back,
//! drawn as skin so its markings (pale plates) fall on it.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use shared::body::{Coat, Layout, RINGS};

use super::trunk::{self, Axes};
use super::{ROUND, Triangle, loft};

/// How much wider than the trunk the rim stands.
const RIM: f32 = 1.45;

/// The shell over the trunk, if it has one.
pub(super) fn shell(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let rise = layout.parts.coat_length as f32;
    if layout.parts.coat_shape != Coat::Shell || rise <= 0.0 {
        return;
    }
    let axes = Axes::of(layout);
    let rings: Vec<Vec<Vec3>> = layout
        .spine
        .rings
        .iter()
        .enumerate()
        .map(|(at, ring)| {
            let middle = trunk::middle_of(&axes, ring);
            let (across, deep) = (ring.half as f32, (ring.belly + ring.back) as f32 / 2.0);
            // Highest over the middle of the back, low over the rump and the neck.
            let share = at as f32 / (RINGS - 1) as f32;
            let dome = 0.3 + 0.7 * (share * PI).sin();
            (0..ROUND)
                .map(|point| {
                    let angle = point as f32 / ROUND as f32 * TAU;
                    let (cos, sin) = (angle.cos(), angle.sin());
                    // Flat underneath (the plastron), domed over the back.
                    let down = if sin > 0.0 {
                        deep * 0.6
                    } else {
                        (deep + rise * dome) * sin
                    };
                    middle + Vec3::X * across * RIM * dome.max(0.8) * cos + axes.front * down
                })
                .collect()
        })
        .collect();
    loft(triangles, &rings);
}
