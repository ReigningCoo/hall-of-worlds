//! The golden handprints either side of the crystal (owner's decision 14), for
//! hands of a person's size: a left one on the left and a right one on the
//! right, thumbs towards the crystal.

use bevy::prelude::*;

use super::shape::{BLACK, GOLD, Rgb, Shape};
use super::wedge::Front;

/// Where the heel of each hand is on the front, how far out from the middle and
/// up its slope, and how long a hand is.
const HEEL: Vec2 = Vec2::new(0.79, 0.55);
const LENGTH: f32 = 0.56;
/// How far the black round it shows, and how far each layer stands off.
const EDGE: f32 = 0.016;
const OFF: [f32; 2] = [0.004, 0.008];

/// A right hand as thick lines with round ends, `(from, to, half its width)`,
/// a hand's length being 1: the palm, then the thumb and fingers.
pub(super) const HAND: [([f32; 2], [f32; 2], f32); 8] = [
    ([-0.08, 0.14], [-0.11, 0.38], 0.1),
    ([0.0, 0.12], [0.0, 0.4], 0.11),
    ([0.08, 0.13], [0.1, 0.36], 0.1),
    ([-0.14, 0.2], [-0.34, 0.47], 0.052),
    ([-0.15, 0.42], [-0.21, 0.8], 0.048),
    ([-0.045, 0.46], [-0.06, 0.93], 0.05),
    ([0.06, 0.45], [0.09, 0.86], 0.047),
    ([0.155, 0.38], [0.23, 0.7], 0.042),
];

/// Corners round each end of a line.
const ROUND: usize = 8;

pub(super) fn build(shape: &mut Shape) {
    for side in [1.0, -1.0] {
        for (edge, colour, off) in [(EDGE, BLACK, OFF[0]), (0.0, GOLD, OFF[1])] {
            for (from, to, half) in HAND {
                let place = |[x, y]: [f32; 2]| {
                    let at = HEEL + Vec2::new(x, y) * LENGTH;
                    Vec2::new(at.x * side, at.y)
                };
                line(
                    shape,
                    (place(from), place(to)),
                    half * LENGTH + edge,
                    (colour, off),
                );
            }
        }
    }
}

/// A line with round ends on the front.
fn line(shape: &mut Shape, (from, to): (Vec2, Vec2), half: f32, (colour, off): (Rgb, f32)) {
    let front = Front::new();
    let ahead = (to - from).normalize_or(Vec2::Y);
    let corners: Vec<Vec3> = [(to, 0.0), (from, std::f32::consts::PI)]
        .into_iter()
        .flat_map(|(end, turn)| {
            (0..=ROUND).map(move |i| {
                let angle = turn + (i as f32 / ROUND as f32 - 0.5) * std::f32::consts::PI;
                end + Vec2::from_angle(angle).rotate(ahead) * half
            })
        })
        .map(|corner| front.at(corner, off))
        .collect();
    shape.face(&corners, front.normal, colour);
}
