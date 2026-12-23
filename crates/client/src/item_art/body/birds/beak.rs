//! A bird's beak: on from its skull through the last of its head's rings, or a water
//! bird's flat bill with any knob on it (`mouth.rs`).

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{HEAD_RINGS, Layout, Snout};

use super::super::{HeadAxes, Shaped, loft, mouth, skin};

/// Horn, until each kind has its own.
const HORN: [u8; 3] = [196, 142, 62];
/// Points round it.
const ROUND: usize = 8;

pub(super) fn build(details: &mut Shaped, layout: &Layout) {
    let Some(shape) = layout.head.shape.filter(|_| layout.head.length > 0) else {
        return;
    };
    let axes = HeadAxes::of(layout, &shape);
    let mut beak = Vec::new();
    if layout.parts.snout == Snout::Bill {
        mouth::build(&mut beak, layout, &shape, &axes);
    }
    // From within the skull, so no gap shows round it.
    let from = skin::skull_rings(&shape).min(HEAD_RINGS - 1) - 1;
    let rings: Vec<Vec<Vec3>> = (shape.rings[from..].iter().enumerate())
        .map(|(at, ring)| {
            let slim = if at == 0 { 0.6 } else { 1.0 };
            let middle = (ring.back - ring.belly) as f32 / 2.0;
            let deep = (ring.back + ring.belly) as f32 / 2.0 * slim;
            (0..ROUND)
                .map(|point| {
                    let (sin, cos) = (point as f32 / ROUND as f32 * TAU).sin_cos();
                    axes.at(
                        ring.along as f32,
                        middle + deep * sin,
                        ring.half as f32 * slim * cos,
                    )
                })
                .collect()
        })
        .collect();
    loft(&mut beak, &rings);
    details.add_smooth(beak);
    details.paint(HORN);
}
