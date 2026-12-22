//! Cutting one convex shape down to what lies inside another.

use bevy::prelude::*;

/// What of the convex shape `shape` lies inside the convex `inside` (its
/// corners either way round): its corners in order, or none.
pub(super) fn clip(shape: &[Vec2], inside: &[Vec2]) -> Vec<Vec2> {
    let mut kept = shape.to_vec();
    let turn = area(inside).signum();
    for (at, &from) in inside.iter().enumerate() {
        let to = inside[(at + 1) % inside.len()];
        // How far to the inner side of this edge a corner is.
        let depth = |corner: Vec2| (to - from).perp_dot(corner - from) * turn;
        let before = std::mem::take(&mut kept);
        for (n, &corner) in before.iter().enumerate() {
            let next = before[(n + 1) % before.len()];
            let (here, there) = (depth(corner), depth(next));
            if here >= 0.0 {
                kept.push(corner);
            }
            if (here > 0.0 && there < 0.0) || (here < 0.0 && there > 0.0) {
                kept.push(corner.lerp(next, here / (here - there)));
            }
        }
    }
    // Only touching along an edge or at a corner.
    if area(&kept).abs() < 1.0e-7 {
        kept.clear();
    }
    kept
}

/// A shape's area, negative when its corners run the other way round.
pub(super) fn area(shape: &[Vec2]) -> f32 {
    let mut twice = 0.0;
    for (n, corner) in shape.iter().enumerate() {
        twice += corner.perp_dot(shape[(n + 1) % shape.len()]);
    }
    twice / 2.0
}

#[cfg(test)]
mod tests;
