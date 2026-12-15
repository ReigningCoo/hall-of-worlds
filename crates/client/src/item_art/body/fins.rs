//! A fish's fins (`shared::body::Parts::fins`, Bestiary plan PR 19): one along
//! the back, swept back from a little behind the middle; a pair low on the
//! sides behind the head; and an upright forked tail fin from the slender
//! stalk at the trunk's end. All thin, drawn with both faces like the
//! feathers they are drawn beside (`features::wings`).

use bevy::prelude::*;
use shared::body::Layout;

use super::Triangle;
use super::trunk::{self, Axes, ring_at};

/// The fins, by the trunk's rings.
pub(super) fn build(triangles: &mut Vec<Triangle>, layout: &Layout) {
    let axes = Axes::of(layout);
    let rings = &layout.spine.rings;
    let length = rings[rings.len() - 1].along as f32;
    let up = -axes.front;
    let mut push = |a: Vec3, b: Vec3, c: Vec3| {
        triangles.push([a, b, c]);
        triangles.push([a, c, b]);
    };
    // How deep the trunk is (half) at its thickest.
    let deep = rings.iter().map(|ring| ring.back).max().unwrap_or(1) as f32;
    // Along the back: its leading edge rising, its trailing edge falling steeply.
    let top = |along: f32| {
        let ring = ring_at(rings, along);
        trunk::middle_of(&axes, &ring) + up * ring.back as f32 * 0.95
    };
    let (start, end) = (length * 0.42, length * 0.72);
    let tip = top(start + (end - start) * 0.7) + up * deep * 0.75 - axes.along * deep * 0.1;
    push(top(start), tip, top(end));
    // A pair behind the head, low on the sides, reaching back and out.
    let side_at = length * 0.86;
    let ring = ring_at(rings, side_at);
    let reach = deep * 0.8;
    for side in [-1.0, 1.0] {
        let out = Vec3::X * side;
        let root = trunk::middle_of(&axes, &ring)
            + out * ring.half as f32 * 0.9
            + axes.front * ring.belly as f32 * 0.4;
        let tip = root - axes.along * reach * 0.6 + out * reach * 0.5 + axes.front * reach * 0.3;
        push(root, tip, root - axes.along * reach * 0.5);
    }
    // The tail fin, upright and forked.
    let stalk = &rings[0];
    let root = trunk::middle_of(&axes, stalk);
    let r = stalk.back as f32;
    let fin = deep * 1.1;
    let (high, low) = (root + up * r * 0.6, root - up * r * 0.6);
    let fork = root - axes.along * fin * 0.55;
    let upper = root - axes.along * fin + up * fin * 0.9;
    let lower = root - axes.along * fin - up * fin * 0.9;
    push(high, upper, fork);
    push(high, fork, low);
    push(low, fork, lower);
}

#[cfg(test)]
mod tests;
