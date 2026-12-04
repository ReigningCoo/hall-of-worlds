//! The Loom (`Craft::Loom`, tailoring plan PR 4): wooden, 1 × 2, its broad
//! loom its own. Four corner posts joined by rails at the top and near the
//! floor; the warp beam at the back (by the wall) wound with pale thread,
//! the warp running level from it to the breast beam at the front, where
//! the woven cloth winds onto the cloth beam below; the heddles' shafts
//! across the warp, the beater hung from the top rails in front of them,
//! and treadles on the floor.

use bevy::prelude::*;
use shared::furniture::{Material, Piece, Wood};

use super::super::CELL_SIZE;
use super::crafting_bench::shelf_band;
use super::tables::Table;
use super::{Grain, INSET, Part};

const C: f32 = CELL_SIZE;
/// How high the frame's top rails are, and the warp.
pub(super) const FRAME_TOP: f32 = C * 0.9;
pub(super) const WARP: f32 = C * 0.48;
/// How thick the posts and rails are.
const POST: f32 = C * 0.05;

/// The Loom's parts.
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let table = Table::of(piece);
    let (deep, long) = (table.length, table.width);
    let (back, _) = shelf_band(piece, deep);
    // The depth from the wall's side (`wall`) to the front (`open`).
    let wall_low = back < deep / 2.0;
    let (wall, open) = match wall_low {
        true => (INSET, deep - INSET),
        false => (deep - INSET, INSET),
    };
    let toward = |from: f32, by: f32| if wall_low { from + by } else { from - by };
    let span = |a: f32, b: f32| (a.min(b), a.max(b));
    let (z0, z1) = (INSET, long - INSET);
    let thread = Material::Wood(Wood::Ash);
    let cloth = Material::Wood(Wood::Cherry);
    let mut parts = Vec::new();
    let mut add = |part: Part, choice: i64| parts.push(table.vary(part, choice));
    // The four posts.
    let mut n = 150;
    for x in [wall, toward(open, -POST)] {
        let (x0, x1) = span(x, toward(x, POST));
        for z in [z0, z1 - POST] {
            let post = Part::block(
                Vec3::new(x0, 0.0, z),
                Vec3::new(x1, FRAME_TOP, z + POST),
                Grain::Up,
            );
            add(post, n);
            n += 1;
        }
        // Rails along the loom at the top and near the floor.
        for y in [C * 0.08, FRAME_TOP - POST] {
            let rail = Part::block(
                Vec3::new(x0, y, z0),
                Vec3::new(x1, y + POST, z1),
                Grain::Across,
            );
            add(rail, n);
            n += 1;
        }
    }
    // Side rails across the depth, at the top, at each end.
    let (d0, d1) = span(wall, open);
    for z in [z0, z1 - POST] {
        let rail = Part::block(
            Vec3::new(d0, FRAME_TOP - POST, z),
            Vec3::new(d1, FRAME_TOP, z + POST),
            Grain::Along,
        );
        add(rail, n);
        n += 1;
    }
    let (w0, w1) = (z0 + POST, z1 - POST);
    // The warp beam by the wall, wound with thread.
    let (b0, b1) = span(toward(wall, POST), toward(wall, POST + C * 0.1));
    let warp_beam = Part::block(
        Vec3::new(b0, WARP - C * 0.1, w0),
        Vec3::new(b1, WARP, w1),
        Grain::Across,
    );
    add(warp_beam.made_of(thread).varied(1.25, false), 170);
    // The breast beam at the front, and the cloth beam under it wound with
    // woven cloth.
    let (f0, f1) = span(toward(open, -POST - C * 0.08), toward(open, -POST));
    let breast = Part::block(
        Vec3::new(f0, WARP - C * 0.05, w0),
        Vec3::new(f1, WARP + C * 0.01, w1),
        Grain::Across,
    );
    add(breast, 171);
    let roll = Part::block(
        Vec3::new(f0, C * 0.22, w0),
        Vec3::new(f1, C * 0.32, w1),
        Grain::Across,
    );
    add(roll.made_of(cloth).varied(1.1, false), 172);
    // The warp, level from beam to beam: pale threads, and the woven cloth
    // nearest the front.
    let (m0, m1) = span(toward(wall, POST + C * 0.1), toward(open, -POST - C * 0.08));
    let cut = toward(open, -POST - C * 0.25);
    let (t0, t1) = span(cut, toward(wall, POST + C * 0.1));
    let threads = Part::block(
        Vec3::new(t0, WARP - C * 0.01, w0 + C * 0.04),
        Vec3::new(t1, WARP, w1 - C * 0.04),
        Grain::Along,
    );
    add(threads.made_of(thread).varied(1.35, false), 173);
    let (c0, c1) = span(cut, toward(open, -POST - C * 0.08));
    let woven = Part::block(
        Vec3::new(c0, WARP - C * 0.01, w0 + C * 0.04),
        Vec3::new(c1, WARP, w1 - C * 0.04),
        Grain::Along,
    );
    add(woven.made_of(cloth).varied(1.15, false), 174);
    // The heddles: two shafts across the warp in the middle, one over it
    // and one under; the beater in front of them, a bar over the warp hung
    // from the top rails by an arm at each end.
    let middle = (m0 + m1) / 2.0;
    let bar = |at: f32, y: f32, thick: f32| {
        Part::block(
            Vec3::new(at - thick / 2.0, y, w0),
            Vec3::new(at + thick / 2.0, y + C * 0.04, w1),
            Grain::Across,
        )
    };
    add(
        bar(middle, WARP + C * 0.14, C * 0.03).varied(0.85, false),
        175,
    );
    add(
        bar(middle, WARP - C * 0.1, C * 0.03).varied(0.85, false),
        176,
    );
    let beater = toward(middle, C * 0.13);
    add(bar(beater, WARP + C * 0.02, C * 0.05), 177);
    for (i, z) in [w0, w1 - C * 0.03].into_iter().enumerate() {
        let arm = Part::block(
            Vec3::new(beater - C * 0.015, WARP + C * 0.02, z),
            Vec3::new(beater + C * 0.015, FRAME_TOP - POST, z + C * 0.03),
            Grain::Up,
        );
        add(arm, 178 + i as i64);
    }
    // Two treadles on the floor towards the front.
    for (i, z) in [long / 2.0 - C * 0.2, long / 2.0 + C * 0.08]
        .into_iter()
        .enumerate()
    {
        let (r0, r1) = span(toward(wall, C * 0.2), toward(open, -POST));
        let treadle = Part::block(
            Vec3::new(r0, 0.0, z),
            Vec3::new(r1, C * 0.03, z + C * 0.12),
            Grain::Along,
        );
        add(treadle, 180 + i as i64);
    }
    parts
}

#[cfg(test)]
mod tests;
