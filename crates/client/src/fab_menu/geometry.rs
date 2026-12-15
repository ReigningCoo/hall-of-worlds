//! The ring's shape, apart from Bevy: where each button goes, which wedge the
//! pointer is in, and pushing the menu in from the window's edges. Everything
//! in interface pixels, angles in radians clockwise from 12 o'clock.

use std::f32::consts::TAU;

use bevy::math::Vec2;

/// A button's width (round), at least a finger's 44.
pub const BUTTON: f32 = 48.0;
/// From the centre to the first ring's buttons' middles: 30° apart is a
/// button and a little between.
pub const RING: f32 = 110.0;
/// The first ring's spacing.
pub const STEP: f32 = TAU / 12.0;
/// The first ring holds this many.
pub const MOST: usize = 12;
/// From the centre to a submenu's buttons' middles, outside the first ring.
pub const OUTER_RING: f32 = RING + BUTTON + 12.0;
/// Round the centre, where nothing is pointed at.
pub const DEAD: f32 = 28.0;
/// Past this the pointer is in a submenu's ring, while one is open.
pub const INNER_LIMIT: f32 = RING + BUTTON / 2.0 + 12.0;
/// Past this the pointer is on nothing.
pub const OUTER_LIMIT: f32 = OUTER_RING + BUTTON / 2.0 + 24.0;
/// Kept clear between the menu and the window's edges.
const EDGE: f32 = 8.0;

/// The angle of the `index`th place of a ring spaced `step` apart from `first`.
pub fn angle(first: f32, index: usize, step: f32) -> f32 {
    (first + index as f32 * step).rem_euclid(TAU)
}

/// Where a button `radius` from `centre` at `angle` has its middle (screen y
/// grows down).
pub fn place(centre: Vec2, radius: f32, angle: f32) -> Vec2 {
    centre + Vec2::new(angle.sin(), -angle.cos()) * radius
}

/// The angle of `at` seen from `centre`.
pub fn bearing(centre: Vec2, at: Vec2) -> f32 {
    let d = at - centre;
    d.x.atan2(-d.y).rem_euclid(TAU)
}

/// The submenu's spacing: the same pixels apart as the first ring, so a
/// smaller angle and more fit.
pub fn outer_step() -> f32 {
    STEP * RING / OUTER_RING
}

/// A submenu's angles: starting at its group item's and going clockwise.
pub fn submenu_angles(parent: f32, count: usize) -> Vec<f32> {
    (0..count).map(|i| angle(parent, i, outer_step())).collect()
}

/// How far apart two angles are, the short way round.
fn apart(a: f32, b: f32) -> f32 {
    let d = (a - b).rem_euclid(TAU);
    d.min(TAU - d)
}

/// The angle nearest `bearing`, if within half a `step` of it: each item's
/// whole wedge answers, not only its circle.
pub fn nearest(angles: &[f32], bearing: f32, step: f32) -> Option<usize> {
    (angles.iter().enumerate())
        .map(|(index, a)| (index, apart(*a, bearing)))
        .filter(|(_, d)| *d <= step / 2.0 + 1e-4)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// What the pointer is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Round the centre.
    Centre,
    /// The first ring's `n`th wedge.
    Inner(usize),
    /// The open submenu's `n`th wedge.
    Outer(usize),
    /// Nothing: a gap between wedges, or past the rings.
    Outside,
}

/// The zone `at` is in, for a menu at `centre` with the first ring's angles
/// `inner`, and an open submenu's `outer`. With no submenu the first ring's
/// wedges reach all the way out, so a quick flick finds them.
pub fn zone(centre: Vec2, at: Vec2, inner: &[f32], outer: Option<&[f32]>) -> Zone {
    let distance = centre.distance(at);
    if distance < DEAD {
        return Zone::Centre;
    }
    if distance > OUTER_LIMIT {
        return Zone::Outside;
    }
    let bearing = bearing(centre, at);
    let found = match outer {
        Some(outer) if distance > INNER_LIMIT => {
            nearest(outer, bearing, outer_step()).map(Zone::Outer)
        }
        _ => nearest(inner, bearing, STEP).map(Zone::Inner),
    };
    found.unwrap_or(Zone::Outside)
}

/// How far the menu reaches from its centre: to the submenu's ring if it may
/// have one.
pub fn extent(has_groups: bool) -> f32 {
    let radius = if has_groups { OUTER_RING } else { RING };
    radius + BUTTON / 2.0 + EDGE
}

/// The menu's centre for a press at `point`, pushed in from the edges of a
/// window `window` across so a circle `extent` round it fits (in the middle,
/// if it can't).
pub fn clamp_centre(point: Vec2, window: Vec2, extent: f32) -> Vec2 {
    let along = |at: f32, across: f32| {
        if across <= extent * 2.0 {
            across / 2.0
        } else {
            at.clamp(extent, across - extent)
        }
    };
    Vec2::new(along(point.x, window.x), along(point.y, window.y))
}

#[cfg(test)]
mod tests;
