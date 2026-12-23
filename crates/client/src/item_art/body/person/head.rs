//! A person's head: its skin through the corners of the face's shape
//! (`face_shape.rs`), from the crown down under the chin and along the jaw to the nape,
//! and on down into the neck where the trunk's skin is cut across it, all one smooth
//! surface.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{FACE_TURNS, Layout, Snout};

use super::super::{Shaped, features, point, skin, trunk};
use super::cut::{Cut, Edge};
use super::oval::{add, join};
use crate::item_art::face_shape::{COLUMNS, FaceShape, ROWS};

/// Corners all the way round: the middle of the face and of the back once, the rest on
/// both sides.
const ROUND: usize = 2 * COLUMNS - 2;
/// How far up from its root the neck is cut.
const CUT: f32 = 0.42;
/// Rings between the cut and the head: how far along each is.
const NECK: [f32; 3] = [0.72, 0.48, 0.24];

/// The shape of a layout's head if it is a person's: not a beast's, a bird's or one
/// between two shapes.
pub(in crate::item_art) fn shape(layout: &Layout) -> Option<FaceShape> {
    let head = layout.head;
    let person = skin::is_person(layout) && head.shape.is_none();
    (person && layout.parts.snout == Snout::Flat).then(|| {
        let half = Vec3::new(
            head.half.0 as f32,
            head.length as f32 / 2.0,
            head.half.1 as f32,
        );
        FaceShape::new(layout, features::skull(layout), half)
    })
}

/// Cuts the trunk's skin across the neck, and goes on from there to the crown.
pub(super) fn build(body: &mut Shaped, layout: &Layout, shape: &FaceShape) {
    let (root, chin) = (trunk::neck_root(layout), point(layout.chin()));
    let cut = Cut {
        at: root.lerp(chin, CUT),
        along: (chin - root).normalize_or(Vec3::Y),
        thick: layout.neck.radius as f32,
    };
    let edge = cut.off(body);
    // As far out as the skin is where it is cut, that way.
    let round = |way: Vec3| {
        let near = |(at, _): &Edge| {
            let from = *at - cut.at;
            let share = (from.normalize_or(way).dot(way) - 0.9).max(0.0);
            (from.length() * share, share)
        };
        let sums = edge.iter().map(near);
        let (far, all) = sums.fold((0.0, 0.0), |sum, one| (sum.0 + one.0, sum.1 + one.1));
        if all > 0.0 { far / all } else { cut.thick }
    };
    // Down from the crown: the head's rows, then the neck's.
    let mut rows: Vec<[Vec3; ROUND]> = (0..ROWS)
        .map(|row| std::array::from_fn(|at| on_side(at, |column| shape.corner(row, column))))
        .collect();
    let [above, lowest] = [rows[ROWS - 2], rows[ROWS - 1]];
    rows.extend(NECK.map(|up| {
        std::array::from_fn(|at| {
            let foot = cut.at + ahead(at) * round(ahead(at));
            let far = foot.distance(lowest[at]) * 0.45;
            let way = (lowest[at] - above[at]).normalize_or(Vec3::NEG_Y);
            let (from, to) = (foot + cut.along * far, lowest[at] + way * far);
            bent([foot, from, to, lowest[at]], up)
        })
    }));
    let crown = shape.middle + Vec3::Y * shape.half.y;
    let normals = normals(crown, &rows);
    let at = |row: usize, at: usize| -> Edge {
        let at = at % ROUND;
        (rows[row][at], normals[row][at])
    };
    for side in 0..ROUND {
        add(body, [(crown, Vec3::Y), at(0, side), at(0, side + 1)]);
        for row in 1..rows.len() {
            let [a, b] = [at(row - 1, side), at(row - 1, side + 1)];
            let [c, d] = [at(row, side), at(row, side + 1)];
            // Across alike on both sides of the face.
            let halves = match side < ROUND / 2 {
                true => [[a, c, d], [a, d, b]],
                false => [[a, c, b], [b, c, d]],
            };
            halves.into_iter().for_each(|half| add(body, half));
        }
    }
    let last: [Edge; ROUND] = std::array::from_fn(|side| at(rows.len() - 1, side));
    let turns: [f32; ROUND] = std::array::from_fn(|at| turn(at) / 360.0);
    join(body, edge, &last, &turns, |place| {
        let from = place - cut.at;
        (from.x.atan2(from.z) / TAU).rem_euclid(1.0)
    });
}

/// How far round a corner is, in degrees from straight ahead towards the left.
fn turn(at: usize) -> f32 {
    match at < COLUMNS {
        true => FACE_TURNS[at] as f32,
        false => 360.0 - FACE_TURNS[ROUND - at] as f32,
    }
}

/// Straight out of the neck there.
fn ahead(at: usize) -> Vec3 {
    let (across, ahead) = turn(at).to_radians().sin_cos();
    Vec3::new(across, 0.0, ahead)
}

/// A corner by its column on the left side, or the same on the right.
fn on_side(at: usize, left: impl Fn(usize) -> Vec3) -> Vec3 {
    match at < COLUMNS {
        true => left(at),
        false => {
            let mirrored = left(ROUND - at);
            mirrored.with_x(-mirrored.x)
        }
    }
}

/// Along a curve from the first point to the last, setting out for the second and
/// coming in from the third.
fn bent([a, b, c, d]: [Vec3; 4], t: f32) -> Vec3 {
    let u = 1.0 - t;
    a * u * u * u + b * 3.0 * u * u * t + c * 3.0 * u * t * t + d * t * t * t
}

/// Which way is out at each corner: square to the lines through its neighbours.
fn normals(crown: Vec3, rows: &[[Vec3; ROUND]]) -> Vec<[Vec3; ROUND]> {
    (0..rows.len())
        .map(|row| {
            std::array::from_fn(|at| {
                let above = if row == 0 { crown } else { rows[row - 1][at] };
                let below = rows[(row + 1).min(rows.len() - 1)][at];
                let round = rows[row][(at + 1) % ROUND] - rows[row][(at + ROUND - 1) % ROUND];
                (above - below).cross(-round).normalize_or(Vec3::Z)
            })
        })
        .collect()
}
