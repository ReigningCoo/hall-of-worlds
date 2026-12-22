//! A saddle's seat: a curved shell over the back, raised at both ends (cantle and
//! pommel), following the back and any hump between them.

use std::f32::consts::PI;

use bevy::prelude::*;
use shared::body::{Layout, RINGS, Ring};

use super::super::Triangle;
use super::super::skin::TWO_HUMPS;
use super::{Fit, STRAP};

/// Points over the back from one side to the other.
const ARC: usize = 9;
/// Along the seat from behind, in shares of it, and how high it stands there, in shares
/// of the back's half width.
const STATIONS: [(f32, f32); 7] = [
    (0.0, 0.36),
    (0.06, 0.34),
    (0.2, 0.18),
    (0.5, 0.14),
    (0.78, 0.18),
    (0.94, 0.32),
    (1.0, 0.34),
];

/// Where the seat begins and ends, in shares of the trunk from the rump to the neck:
/// between two humps, and behind high shoulders.
pub(super) fn place(layout: &Layout) -> [f32; 2] {
    let rings = &layout.spine.rings;
    let (first, last) = (rings[0].along as f32, rings[RINGS - 1].along as f32);
    let share = |back: f32| (back * layout.spine.shoulders as f32 - first) / (last - first);
    match (layout.parts.humps, layout.parts.hump_along) {
        (2.., _) => {
            let ([behind, before], long) = TWO_HUMPS;
            [share(behind + long * 0.8), share(before - long * 0.8)]
        }
        (1, 1..) => [0.4, 0.66],
        _ => [0.48, 0.75],
    }
}

/// The seat between these shares of the trunk, whose ring at a share is `at`.
pub(super) fn build(
    triangles: &mut Vec<Triangle>,
    fit: &Fit,
    [from, to]: [f32; 2],
    at: impl Fn(f32) -> Ring,
) {
    // Its top and its underside at each point.
    let stations = STATIONS.map(|(share, high)| {
        let ring = at(from + (to - from) * share);
        let high = ring.half as f32 * high;
        std::array::from_fn::<[Vec3; 2], ARC, _>(|point| {
            let angle = PI + 0.35 + (PI - 0.7) * point as f32 / (ARC - 1) as f32;
            // Thin at its lower edges.
            let edge = (point.min(ARC - 1 - point) as f32 / 2.0).min(1.0);
            let high = STRAP * 3.0 + high * (0.4 + 0.6 * edge);
            [high, STRAP].map(|out| fit.outside(&ring, angle, out, 0.0))
        })
    });
    let mut face = |[a, b, c, d]: [Vec3; 4], out: Vec3| {
        let forward = (b - a).cross(c - a).dot(out) >= 0.0;
        for [p, q, r] in [[a, b, c], [a, c, d]] {
            triangles.push(if forward { [p, q, r] } else { [p, r, q] });
        }
    };
    for pair in stations.windows(2) {
        let [behind, before] = [pair[0], pair[1]];
        for point in 1..ARC {
            let last = point - 1;
            let out = behind[point][0] - behind[point][1];
            for (side, out) in [(0, out), (1, -out)] {
                let round = [
                    behind[last][side],
                    behind[point][side],
                    before[point][side],
                    before[last][side],
                ];
                face(round, out);
            }
        }
        // Its lower edges.
        for (edge, inner) in [(0, 1), (ARC - 1, ARC - 2)] {
            let round = [
                behind[edge][0],
                behind[edge][1],
                before[edge][1],
                before[edge][0],
            ];
            face(round, behind[edge][0] - behind[inner][0]);
        }
    }
    // Its ends, only as deep as it is thick.
    let long = stations[STATIONS.len() - 1][0][1] - stations[0][0][1];
    for (end, out) in [(stations[0], -long), (stations[STATIONS.len() - 1], long)] {
        for pair in end.windows(2) {
            face([pair[0][0], pair[1][0], pair[1][1], pair[0][1]], out);
        }
    }
}
