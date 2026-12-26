//! Feathers side by side as one thin closed sheet: columns of points from their roots
//! to their tips, every other one along a feather's shaft and the rest where two meet,
//! a little short of it. Its underside has fewer rows, as it is hardly seen.

use bevy::prelude::*;

use super::super::Shaped;
use crate::item_art::body::shaped::WingShare;

#[derive(Clone, Copy)]
pub(in crate::item_art::body) struct Point {
    pub(in crate::item_art::body) at: Vec3,
    /// Out of its upper side.
    pub(in crate::item_art::body) out: Vec3,
    pub(in crate::item_art::body) share: Option<WingShare>,
}

/// Columns, each of as many points.
pub(in crate::item_art::body) struct Sheet(pub(in crate::item_art::body) Vec<Vec<Point>>);

/// How light a feather is underneath.
pub(super) const BELOW: u8 = 200;

impl Sheet {
    /// Adds it, this thick in the middle, its underside through these rows in one shade,
    /// each face above in that of its column and row (a share of the feathers' own
    /// colour).
    pub(in crate::item_art::body) fn add(
        &self,
        feathers: &mut Shaped,
        thick: f32,
        (under, below): (&[usize], u8),
        shade: impl Fn(usize, usize) -> u8,
    ) {
        self.add_wound(feathers, (thick, None), (under, below), shade);
    }

    /// The same, its upper side the one its columns then its rows go round clockwise as
    /// it is seen (or the other way), if given, rather than the one its points face as it
    /// lies: for one folded so close that it may lie over itself.
    pub(in crate::item_art::body) fn add_wound(
        &self,
        feathers: &mut Shaped,
        (thick, clockwise): (f32, Option<bool>),
        (under, below): (&[usize], u8),
        shade: impl Fn(usize, usize) -> u8,
    ) {
        let rows: Vec<usize> = (0..self.0[0].len()).collect();
        let last = rows.len() - 1;
        let columns = self.0.len() - 1;
        for (rows, side) in [(&rows[..], 1.0), (under, -1.0)] {
            for column in 0..columns {
                for pair in rows.windows(2) {
                    let point = |column: usize, row: usize| {
                        let mut point = self.0[column][row];
                        let edge = [0, columns].contains(&column) || [0, last].contains(&row);
                        if side < 0.0 {
                            if !edge {
                                point.at -= point.out * thick;
                            }
                            point.out = -point.out;
                        }
                        point
                    };
                    let corners = [
                        point(column, pair[0]),
                        point(column + 1, pair[0]),
                        point(column + 1, pair[1]),
                        point(column, pair[1]),
                    ];
                    let light = match side < 0.0 {
                        true => below,
                        false => shade(column, pair[0]),
                    };
                    let turned = match clockwise {
                        Some(clockwise) => clockwise == (side < 0.0),
                        None => faces_away(&corners),
                    };
                    wound(feathers, corners, turned, light);
                }
            }
        }
    }
}

/// Two faces turned to face out of these corners.
pub(in crate::item_art::body) fn quad(feathers: &mut Shaped, corners: [Point; 4], light: u8) {
    wound(feathers, corners, faces_away(&corners), light);
}

/// Whether these corners go round the other way from how they face.
fn faces_away([a, b, c, d]: &[Point; 4]) -> bool {
    let across = (c.at - a.at).cross(d.at - b.at);
    across.dot(a.out + b.out + c.out + d.out) < 0.0
}

/// Two faces going round these corners, or the other way.
fn wound(feathers: &mut Shaped, [a, b, c, d]: [Point; 4], turned: bool, light: u8) {
    // Cut the shorter way across.
    let faces = match a.at.distance_squared(c.at) <= b.at.distance_squared(d.at) {
        true => [[a, b, c], [a, c, d]],
        false => [[b, c, d], [b, d, a]],
    };
    for [p, q, r] in faces {
        let size = (q.at - p.at).cross(r.at - p.at).length();
        if size < 0.01 {
            continue;
        }
        let face = if turned { [p, r, q] } else { [p, q, r] };
        feathers.triangles.push(face.map(|point| point.at));
        feathers.normals.push(face.map(|point| point.out));
        if let [Some(p), Some(q), Some(r)] = face.map(|point| point.share) {
            feathers.shares.push([p, q, r]);
        }
        feathers.paint([light; 3]);
    }
}
