//! How much of the view the shadow map covers: only from the nearest ground
//! the camera sees to the furthest, as the camera is far away and the map has
//! only so many pixels (one cascade, all WebGL 2 allows).

use bevy::prelude::*;

/// How far the ground may rise and fall from where the player stands, in
/// world units (four cells).
const RISES: f32 = 96.0;

/// The furthest shadows are drawn, as a multiple of the nearest, unless the
/// middle of the view is further still: looking low, the ground runs on to the
/// horizon.
const MOST_DEPTH: f32 = 2.5;

/// Both ends are rounded out to this, so the map's pixels keep their size
/// (and shadows' edges stay still) as the view moves a little.
const STEP: f32 = 64.0;

/// The nearest and furthest ground seen by a camera at `view` with this
/// vertical field of view (radians), over ground at height `ground`: how far
/// ahead of it, in world units.
pub(super) fn seen(view: &Transform, field: f32, ground: f32) -> (f32, f32) {
    let half = (field / 2.0).tan();
    // How far ahead the ray through the screen's top (1) or bottom (-1)
    // meets the height `at`, if it comes down to it.
    let meets = |side: f32, at: f32| {
        let ray = *view.forward() + *view.up() * half * side;
        (ray.y < -1e-3).then(|| (view.translation.y - at) / -ray.y)
    };
    let nearest = meets(-1.0, ground + RISES).unwrap_or(0.0).max(1.0);
    let near = ((nearest / STEP).floor() * STEP).max(1.0);
    // Zoomed right in, the nearest ground tells nothing: the middle's does.
    let middle = meets(0.0, ground - RISES).unwrap_or(near);
    let most = (near * MOST_DEPTH).max(middle);
    let furthest = meets(1.0, ground - RISES).unwrap_or(most).min(most);
    let far = (furthest / STEP).ceil() * STEP;
    (near, far.max(near + STEP))
}

#[cfg(test)]
mod tests;
