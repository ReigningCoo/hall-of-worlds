//! A beetle's wing cases (`shared::body::Coat::WingCases`, Bestiary plan PR 12):
//! two hard domes over its abdomen (`features.rs`), one each side, meeting in a
//! crease down the middle of its back, a little wider and higher than the
//! abdomen they cover, drawn as skin in its shell's colour.

use bevy::prelude::*;
use shared::body::{Coat, Layout, Side};

use super::trunk::Axes;
use super::{Triangle, blob};

/// The wing cases over the abdomen, if it has them.
pub(super) fn cases(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let parts = layout.parts;
    if parts.coat_shape != Coat::WingCases || parts.abdomen <= 0 {
        return;
    }
    let f = |value: i32| value as f32;
    let (across, deep) = (f(layout.spine.chest.half.0), f(layout.spine.chest.half.1));
    let (length, rise) = (f(parts.abdomen), f(parts.coat_length));
    let axes = Axes::of(layout);
    // The abdomen's middle (as `features::abdomen`'s), and up from it: a level
    // body's front is its belly.
    let middle = axes.at(-length / 2.0) - axes.front * deep * 0.2;
    let up = -axes.front;
    for side in Side::BOTH {
        let out = side.sign() as f32;
        blob(
            triangles,
            middle
                + Vec3::X * out * across * 0.62
                + up * (deep * 0.25 + rise * 0.5)
                + axes.along * length * 0.03,
            Vec3::new(across * 0.72, deep * 1.2 + rise * 0.5, length * 0.53),
        );
    }
}
