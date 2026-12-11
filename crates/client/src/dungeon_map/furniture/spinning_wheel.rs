//! The Spinning Wheel (`Craft::SpinningWheel`, tailoring plan PR 4):
//! wooden, 1 × 1. A sloping stock on three legs, a great wheel standing up
//! over its back half on two posts (an eight-sided rim, crossed spokes and a
//! hub), the flyer with its bobbin at the other end, a distaff dressed with
//! pale fibre, and a treadle on the floor; Cards and a Spindle lie on the
//! front of the stock.

use bevy::prelude::*;
use shared::crafting_bench::SPINNING_WHEEL_TOOLS;
use shared::furniture::{Material, Piece, Wood};
use shared::item::ItemKind;

use super::super::CELL_SIZE;
use super::crafting_bench::shelf_band;
use super::frame::Frame;
use super::tables::Table;
use super::{Grain, Part};
use crate::common::DrawOrigin;

const C: f32 = CELL_SIZE;
/// How high the stock's top is, and how thick it is.
pub(super) const STOCK_TOP: f32 = C * 0.3;
const STOCK: f32 = C * 0.04;
/// The wheel: its hub's height and where along it stands, its radius and
/// the rim's thickness.
pub(super) const HUB: f32 = C * 0.6;
const HUB_ALONG: f32 = C * 0.36;
const RADIUS: f32 = C * 0.27;
const RIM: f32 = C * 0.03;
/// How thick the wheel is across the depth.
const THIN: f32 = C * 0.02;

/// The Spinning Wheel's parts.
pub(super) fn parts(piece: &Piece) -> Vec<Part> {
    let table = Table::of(piece);
    let (deep, long) = (table.length, table.width);
    let (back, front) = shelf_band(piece, deep);
    let wall_low = back < deep / 2.0;
    // The stock's band across the depth, and the wheel's plane at its back.
    let (s0, s1) = (deep / 2.0 - C * 0.16, deep / 2.0 + C * 0.16);
    let wheel_x = match wall_low {
        true => (back + front) / 2.0 + C * 0.06,
        false => (back + front) / 2.0 - C * 0.06,
    };
    let block = |low: Vec3, high: Vec3, grain: Grain| Part::block(low, high, grain);
    let mut parts = Vec::new();
    let mut add = |part: Part, choice: i64| parts.push(table.vary(part, choice));
    // The stock, and three legs under it: two at the wheel's end, one at
    // the flyer's.
    let (z0, z1) = (C * 0.12, long - C * 0.12);
    add(
        block(
            Vec3::new(s0, STOCK_TOP - STOCK, z0),
            Vec3::new(s1, STOCK_TOP, z1),
            Grain::Across,
        ),
        110,
    );
    let leg = |x: f32, z: f32| {
        block(
            Vec3::new(x - C * 0.02, 0.0, z - C * 0.02),
            Vec3::new(x + C * 0.02, STOCK_TOP - STOCK, z + C * 0.02),
            Grain::Up,
        )
    };
    add(leg(s0 + C * 0.03, z0 + C * 0.06), 111);
    add(leg(s1 - C * 0.03, z0 + C * 0.06), 112);
    add(leg(deep / 2.0, z1 - C * 0.06), 113);
    // Two posts holding the wheel's axle, either side of it.
    for (i, x) in [wheel_x - C * 0.04, wheel_x + C * 0.04]
        .into_iter()
        .enumerate()
    {
        let post = block(
            Vec3::new(x - C * 0.012, STOCK_TOP, HUB_ALONG - C * 0.02),
            Vec3::new(x + C * 0.012, HUB + C * 0.02, HUB_ALONG + C * 0.02),
            Grain::Up,
        );
        add(post, 114 + i as i64);
    }
    for (i, part) in wheel(wheel_x).into_iter().enumerate() {
        add(part, 120 + i as i64);
    }
    // The flyer and its bobbin at the other end, on two short maidens.
    let flyer_along = long - C * 0.25;
    for (i, z) in [flyer_along - C * 0.07, flyer_along + C * 0.07]
        .into_iter()
        .enumerate()
    {
        let maiden = block(
            Vec3::new(wheel_x - C * 0.015, STOCK_TOP, z - C * 0.015),
            Vec3::new(wheel_x + C * 0.015, C * 0.46, z + C * 0.015),
            Grain::Up,
        );
        add(maiden, 140 + i as i64);
    }
    let fibre = Material::Wood(Wood::Ash);
    let bobbin = block(
        Vec3::new(wheel_x - C * 0.03, C * 0.4, flyer_along - C * 0.055),
        Vec3::new(wheel_x + C * 0.03, C * 0.45, flyer_along + C * 0.055),
        Grain::Across,
    );
    add(bobbin.made_of(fibre).varied(1.2, false), 142);
    // The distaff at the far end, dressed with fibre.
    let (dz, dx) = (long - C * 0.12, wheel_x);
    let staff = block(
        Vec3::new(dx - C * 0.01, STOCK_TOP, dz - C * 0.01),
        Vec3::new(dx + C * 0.01, C * 0.78, dz + C * 0.01),
        Grain::Up,
    );
    add(staff, 143);
    let dressed = block(
        Vec3::new(dx - C * 0.045, C * 0.6, dz - C * 0.045),
        Vec3::new(dx + C * 0.045, C * 0.76, dz + C * 0.045),
        Grain::Up,
    );
    add(dressed.made_of(fibre).varied(1.3, false), 144);
    // The treadle on the floor under the wheel.
    let treadle = block(
        Vec3::new(s0 + C * 0.02, 0.0, HUB_ALONG - C * 0.08),
        Vec3::new(s1 - C * 0.02, C * 0.03, HUB_ALONG + C * 0.08),
        Grain::Across,
    );
    add(treadle, 145);
    parts
}

/// The wheel in the plane across `x`: an eight-sided rim (straight sides
/// and four leaning ones), two upright and two leaning spokes, and a hub.
fn wheel(x: f32) -> Vec<Part> {
    let (c, s) = (RADIUS * 0.924, RADIUS * 0.383);
    let (x0, x1) = (x - THIN / 2.0, x + THIN / 2.0);
    let at = |dz: f32, dy: f32| Vec3::new(0.0, HUB + dy, HUB_ALONG + dz);
    let span = |low: Vec3, high: Vec3, grain: Grain| {
        Part::block(
            Vec3::new(x0, low.y, low.z),
            Vec3::new(x1, high.y, high.z),
            grain,
        )
    };
    let mut parts = vec![
        // Top and bottom, then the two upright sides.
        span(at(-s, c - RIM), at(s, c), Grain::Across),
        span(at(-s, -c), at(s, -c + RIM), Grain::Across),
        span(at(-c, -s), at(-c + RIM, s), Grain::Up),
        span(at(c - RIM, -s), at(c, s), Grain::Up),
    ];
    // The four leaning sides: each from its foot at ±s up to ±c, its top
    // moved towards the middle or away from it.
    for (foot, lean) in [
        (at(c - RIM, s), s - c),
        (at(-c, s), c - s),
        (at(s - RIM, -c), c - s),
        (at(-s, -c), s - c),
    ] {
        let side = span(foot, foot + Vec3::new(0.0, c - s, RIM), Grain::Up);
        parts.push(side.leaning(Vec2::new(0.0, lean)));
    }
    // Spokes: one upright, one level, two leaning across; then the hub.
    let spoke = C * 0.012;
    parts.push(span(at(-spoke, -c), at(spoke, c), Grain::Up));
    parts.push(span(at(-c, -spoke), at(c, spoke), Grain::Across));
    let d = RADIUS * 0.66;
    for (z, lean) in [(-d, 2.0 * d), (d - spoke * 2.0, -2.0 * d)] {
        let across = span(at(z, -d), at(z + spoke * 2.0, d), Grain::Up);
        parts.push(across.leaning(Vec2::new(0.0, lean)));
    }
    parts.push(Part::block(
        Vec3::new(x0 - C * 0.01, HUB - C * 0.03, HUB_ALONG - C * 0.03),
        Vec3::new(x1 + C * 0.01, HUB + C * 0.03, HUB_ALONG + C * 0.03),
        Grain::Across,
    ));
    parts
}

/// Where a tool of `kind` lies on the Spinning Wheel `piece` in the world
/// (on the level's flat floor), and its room, or `None` for a kind it never
/// holds: on the front of the stock, between the wheel and the flyer.
pub(super) fn tool_spot(piece: &Piece, origin: DrawOrigin, kind: ItemKind) -> Option<(Vec3, f32)> {
    let place = SPINNING_WHEEL_TOOLS.iter().position(|&tool| tool == kind)?;
    let table = Table::of(piece);
    let (back, _) = shelf_band(piece, table.length);
    let front = match back < table.length / 2.0 {
        true => table.length / 2.0 + C * 0.1,
        false => table.length / 2.0 - C * 0.1,
    };
    let along = [C * 0.3, C * 0.58][place];
    let at = Vec3::new(front, STOCK_TOP, along);
    Some((Frame::of(piece, origin).place(at), C * 0.22))
}

#[cfg(test)]
mod tests;
