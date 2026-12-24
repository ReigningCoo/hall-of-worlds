//! Fins: thin closed blades on rays, thickest where they leave the body and coming to an
//! edge all round, in shades of the coat.

use bevy::prelude::*;

use super::super::Shaped;
use super::super::details::shade;
use super::Line;
use super::kinds::{Paired, Upright};

/// How far out along a ray its points are, and how thick the fin is there.
const ROWS: [(f32, f32); 4] = [(0.0, 1.0), (0.4, 0.7), (0.78, 0.36), (1.0, 0.0)];

pub(super) fn build(details: &mut Shaped, line: &Line, coat: [u8; 3]) {
    for fin in line.kind.upright {
        add(details, line, &upright(line, fin), coat);
    }
    add(details, line, &tail(line), coat);
    for fin in line.kind.paired {
        let rays = paired(line, fin);
        add(details, line, &rays, coat);
        let over = |[from, to]: &[Vec3; 2]| [from, to].map(|at| at.with_x(-at.x));
        let right: Vec<_> = rays.iter().map(over).collect();
        add(details, line, &right, coat);
    }
}

fn upright(line: &Line, fin: &Upright) -> Vec<[Vec3; 2]> {
    let (turn, up) = match fin.under {
        true => (-0.25, line.axes.front),
        false => (0.25, line.up()),
    };
    (fin.rays.iter())
        .map(|&[along, high, back]| {
            let on = line.oval(along).point(turn);
            let to = on + (up * high - line.axes.along * back) * line.deep;
            [on - up * line.deep * 0.06, to]
        })
        .collect()
}

/// Fanning out of the stalk.
fn tail(line: &Line) -> Vec<[Vec3; 2]> {
    let stalk = line.oval(0.0);
    let last = (line.kind.tail.len() - 1) as f32;
    (line.kind.tail.iter().enumerate())
        .map(|(ray, &[back, up])| {
            let root = stalk.at + stalk.top * stalk.up * 0.94 * (1.0 - 2.0 * ray as f32 / last);
            let to = stalk.at + (line.up() * up - line.axes.along * back) * line.deep;
            [root + line.axes.along * line.deep * 0.04, to]
        })
        .collect()
}

fn paired(line: &Line, fin: &Paired) -> Vec<[Vec3; 2]> {
    let last = (fin.rays.len() - 1) as f32;
    let (from, to) = (Vec2::from(fin.from), Vec2::from(fin.to));
    (fin.rays.iter().enumerate())
        .map(|(ray, &[back, out, up])| {
            let place = from.lerp(to, ray as f32 / last);
            let oval = line.oval(place.x);
            let on = oval.point(place.y);
            let way = Vec3::X * out + line.up() * up - line.axes.along * back;
            [on.lerp(oval.at, 0.08), on + way * line.deep]
        })
        .collect()
}

/// A blade through rays from their roots to their ends.
fn add(details: &mut Shaped, line: &Line, rays: &[[Vec3; 2]], coat: [u8; 3]) {
    let last = rays.len() - 1;
    let at = |ray: usize, row: usize| rays[ray][0].lerp(rays[ray][1], ROWS[row].0);
    // Out of one of its flat sides.
    let out = (rays.windows(2))
        .map(|pair| (pair[0][1] - pair[1][0]).cross(pair[1][1] - pair[0][0]))
        .sum::<Vec3>()
        .normalize_or(Vec3::X);
    let point = |ray: usize, row: usize, side: f32| {
        let edge = if ray == 0 || ray == last { 0.0 } else { 1.0 };
        at(ray, row) + out * side * edge * ROWS[row].1 * line.kind.thick * line.deep
    };
    let [even, odd, end] = line.kind.light;
    // Its two ends together, rows from the root outwards, so each is one colour.
    for row in 0..ROWS.len() - 1 {
        for odd_ones in [false, true] {
            let mut faces = Vec::new();
            for ray in (0..last).filter(|ray| (ray % 2 == 1) == odd_ones) {
                for side in [1.0, -1.0] {
                    let [a, b] = [ray, ray + 1].map(|ray| point(ray, row, side));
                    let [c, d] = [ray, ray + 1].map(|ray| point(ray, row + 1, side));
                    for face in [[a, b, d], [a, d, c]] {
                        faces.push(super::super::details::outwards(face, out * side));
                    }
                }
            }
            faces.retain(|[a, b, c]| (*b - *a).cross(*c - *a).length_squared() > 0.001);
            details.add_smooth(faces);
            let light = if odd_ones { odd } else { even };
            let light = if row == ROWS.len() - 2 { end } else { light };
            details.paint(shade(coat, light));
        }
    }
}
