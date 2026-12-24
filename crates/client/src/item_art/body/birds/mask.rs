//! A swan's mask: bare black skin from its bill back to a point at each eye.

use bevy::prelude::*;

use super::super::{Shaped, Triangle, details};
use details::{Face, on_both};

/// From the eye to within the bill: the way out from inside the head, and how far up and
/// down from it the skin is bare there.
const PLACES: [(Vec3, f32); 6] = [
    (Vec3::new(0.91, 0.32, 0.3), 0.05),
    (Vec3::new(0.82, 0.25, 0.5), 0.09),
    (Vec3::new(0.7, 0.18, 0.7), 0.14),
    (Vec3::new(0.54, 0.1, 0.84), 0.2),
    (Vec3::new(0.34, 0.03, 0.94), 0.27),
    (Vec3::new(0.08, 0.0, 1.0), 0.3),
];
/// How far off the skin it lies, in the head's length.
const OFF: f32 = 0.03;

pub(super) fn build(details: &mut Shaped, face: &Face, colour: [u8; 3]) {
    let from = face.inside(0.2);
    let on = |(way, wide): (Vec3, f32), side: f32| {
        let spot = face.on(from, face.way(way.x, way.y + wide * side, way.z));
        (spot.off(OFF * face.long), spot.out)
    };
    let mut bare: Vec<Triangle> = Vec::new();
    for pair in PLACES.windows(2) {
        for (low, high) in [(-1.0, 0.0), (0.0, 1.0)] {
            let [(a, out), (b, _), (c, _), (d, _)] = [
                on(pair[0], low),
                on(pair[0], high),
                on(pair[1], high),
                on(pair[1], low),
            ];
            for half in [[a, b, c], [a, c, d]] {
                bare.push(details::outwards(half, out));
            }
        }
    }
    details.add_smooth(on_both(bare));
    details.paint(colour);
}
