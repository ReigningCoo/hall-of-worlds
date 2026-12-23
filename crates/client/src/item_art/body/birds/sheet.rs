//! Feathers side by side as one thin closed sheet: columns of points from their roots
//! to their tips, every other one along a feather's shaft and the rest where two meet,
//! a little short of it. Its underside has fewer rows, as it is hardly seen.

use bevy::prelude::*;

use super::super::Shaped;
use crate::item_art::body::shaped::WingShare;

#[derive(Clone, Copy)]
pub(super) struct Point {
    pub(super) at: Vec3,
    /// Out of its upper side.
    pub(super) out: Vec3,
    pub(super) share: Option<WingShare>,
}

/// Columns, each of as many points.
pub(super) struct Sheet(pub(super) Vec<Vec<Point>>);

/// How light a feather is underneath.
pub(super) const BELOW: u8 = 200;

impl Sheet {
    /// Adds it, this thick in the middle, its underside through these rows in one shade,
    /// each face above in that of its column and row (a share of the feathers' own
    /// colour).
    pub(super) fn add(
        &self,
        feathers: &mut Shaped,
        thick: f32,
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
                    quad(feathers, corners, light);
                }
            }
        }
    }
}

/// Two faces turned to face out of these corners.
pub(super) fn quad(feathers: &mut Shaped, [a, b, c, d]: [Point; 4], light: u8) {
    let across = (c.at - a.at).cross(d.at - b.at);
    let turned = across.dot(a.out + b.out + c.out + d.out) < 0.0;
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
