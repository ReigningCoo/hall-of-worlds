//! A blended skin's surface as triangles ("surface nets"): space is cut into small
//! cubes, each the skin passes through gets one point, moved onto the skin, and the
//! points of the cubes round each crossing are joined. Bodies are the same on both
//! sides, so only the left half is worked out, and mirrored. Which way out each point
//! is comes from the solids themselves, so the shading is as smooth as they are.

use bevy::prelude::*;

use super::super::{Shaped, Triangle};
use super::blend::Blend;
use super::grid::Grid;

/// A point of the skin and which way is out of it there.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec3,
    out: Vec3,
}

/// The skin's triangles, smooth, and the size of the cubes they are from.
pub(super) fn build(blend: &Blend) -> (Shaped, f32) {
    let grid = Grid::of(blend);
    let corners = corners(&grid, blend);
    let mut faces = Faces::default();
    let [wide, tall, long] = grid.size;
    for z in 1..long - 1 {
        for y in 1..tall - 1 {
            for x in 1..wide - 1 {
                let here = grid.inside([x, y, z]);
                let at =
                    |dx: usize, dy: usize, dz: usize| corners[grid.index([x - dx, y - dy, z - dz])];
                // Each edge from this corner that the skin crosses, by the four cubes
                // round it.
                if here != grid.inside([x + 1, y, z]) {
                    let round = [at(0, 1, 1), at(0, 0, 1), at(0, 0, 0), at(0, 1, 0)];
                    faces.quad(round, !here);
                }
                if here != grid.inside([x, y + 1, z]) {
                    let round = [at(1, 0, 1), at(1, 0, 0), at(0, 0, 0), at(0, 0, 1)];
                    faces.quad(round, !here);
                }
                if here != grid.inside([x, y, z + 1]) {
                    let round = [at(1, 1, 0), at(0, 1, 0), at(0, 0, 0), at(1, 0, 0)];
                    faces.quad(round, !here);
                }
            }
        }
    }
    let skin = Shaped::with_normals(faces.triangles, faces.normals);
    (skin, grid.cube)
}

#[derive(Default)]
struct Faces {
    triangles: Vec<Triangle>,
    normals: Vec<Triangle>,
}

impl Faces {
    /// Four corners in turn as two triangles, and the same on the other side of the
    /// body; `turned` if out is the other way round them.
    fn quad(&mut self, corners: [Option<Corner>; 4], turned: bool) {
        let [Some(a), Some(b), Some(c), Some(d)] = corners else {
            return;
        };
        // Cut along the shorter way across, so the surface follows the body.
        let faces = match a.at.distance_squared(c.at) <= b.at.distance_squared(d.at) {
            true => [[a, b, c], [a, c, d]],
            false => [[b, c, d], [b, d, a]],
        };
        for [p, q, r] in faces {
            let face = if turned { [p, r, q] } else { [p, q, r] };
            self.add(face);
            let [p, q, r] = face.map(|corner| Corner {
                at: mirrored(corner.at),
                out: mirrored(corner.out),
            });
            self.add([p, r, q]);
        }
    }

    fn add(&mut self, face: [Corner; 3]) {
        self.triangles.push(face.map(|corner| corner.at));
        self.normals.push(face.map(|corner| corner.out));
    }
}

fn mirrored(at: Vec3) -> Vec3 {
    Vec3::new(-at.x, at.y, at.z)
}

/// The corner in each cube the skin passes through.
fn corners(grid: &Grid, blend: &Blend) -> Vec<Option<Corner>> {
    let mut corners = vec![None; grid.len()];
    let [wide, tall, long] = grid.size;
    for z in 0..long - 1 {
        for y in 0..tall - 1 {
            for x in 0..wide - 1 {
                let Some(middle) = grid.crossing([x, y, z]) else {
                    continue;
                };
                let mut corner = onto(blend, middle, grid.cube);
                // Once more where creases may have led it astray, for worn things fit
                // this skin closely.
                if blend.outline.is_some() {
                    corner = onto(blend, corner.at, grid.cube);
                }
                // The first column straddles the body's middle: exactly on it, facing
                // neither side.
                if x == 0 {
                    corner.at.x = 0.0;
                    corner.out.x = 0.0;
                }
                corner.out = corner.out.normalize_or(Vec3::Y);
                corners[grid.index([x, y, z])] = Some(corner);
            }
        }
    }
    corners
}

/// A point near the skin moved onto it, never further than half a cube.
fn onto(blend: &Blend, point: Vec3, cube: f32) -> Corner {
    let (outside, out) = blend.way_out(point, cube * 0.15);
    let steep = out.length_squared().max(0.05);
    Corner {
        at: point - (out * (outside / steep)).clamp_length_max(cube * 0.5),
        out,
    }
}
