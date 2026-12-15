//! A floating eye's one great eye (Bestiary plan PR 16): a white bulging from the
//! front of its ball, a gold iris on it and a black pupil, each a flattened blob a
//! little in front of the last so they show in order.

use bevy::prelude::*;
use shared::body::Layout;

use super::trunk::Axes;
use super::{Triangle, blob};

/// The eye's white, iris and pupil, in that order; nothing unless it floats.
pub(in crate::item_art) fn great_eye(layout: &Layout) -> [Vec<Triangle>; 3] {
    let mut parts = [Vec::new(), Vec::new(), Vec::new()];
    if !layout.parts.floating {
        return parts;
    }
    // The ball is as tall as it is across, its middle halfway up its spine.
    let r = layout.spine.neck_base as f32 / 2.0;
    let axes = Axes::of(layout);
    let middle = axes.at(r);
    // (forwards from the middle, across, deep), as shares of the ball's radius.
    let shapes = [(0.78, 0.55, 0.3), (1.02, 0.3, 0.08), (1.07, 0.14, 0.05)];
    for (triangles, (out, across, deep)) in parts.iter_mut().zip(shapes) {
        let at = middle + axes.front * (r * out);
        blob(triangles, at, Vec3::new(r * across, r * across, r * deep));
    }
    parts
}
