//! A crocodile's armour: rows of keeled scutes along its back from the neck to the
//! hips, and two crests of them down its tail that become one.

use bevy::prelude::*;
use shared::body::{Layout, RINGS};

use super::super::details::{on_both, outwards};
use super::super::trunk::{Axes, middle_of, ring_at};
use super::super::{Skin, Triangle};
use super::tail::TailLine;

/// How many there are from the hips to the neck, and how far round from the top each
/// row on the left is, in degrees.
const ALONG: usize = 13;
const ROWS: [f32; 3] = [10.0, 30.0, 52.0];
/// How many crests of the tail are double and single.
const DOUBLE: usize = 9;
const SINGLE: usize = 9;
/// Where the two become one.
const JOINED: f32 = 0.5;

pub(super) fn build(layout: &Layout, skin: &Skin) -> Vec<Triangle> {
    let mut left = Vec::new();
    let axes = Axes::of(layout);
    let rings = &layout.spine.rings;
    let (from, to) = (rings[1].along as f32, rings[RINGS - 1].along as f32 * 1.02);
    let step = (to - from) / ALONG as f32;
    for at in 0..ALONG {
        let along = from + step * (at as f32 + 0.5);
        let middle = middle_of(&axes, &ring_at(rings, along));
        for (row, turn) in ROWS.into_iter().enumerate() {
            // Fewer at the ends, where it is narrower.
            if row == 2 && !(2..ALONG - 2).contains(&at) {
                continue;
            }
            let (sin, cos) = turn.to_radians().sin_cos();
            let way = axes.along.cross(Vec3::X) * -0.0 + Vec3::X * sin - axes.front * cos;
            let far = skin.leaves(middle, way, step * 6.0);
            let on = middle + way * far;
            let out = skin.way_out(on, step * 0.2);
            let size = 1.0 - 0.18 * row as f32;
            left.extend(keeled(on, out, axes.along, step, size));
        }
    }
    if let Some(line) = TailLine::of(layout) {
        left.extend(crests(&line, step));
    }
    on_both(left)
}

/// One scute: a plate with a keel rising towards its back edge.
pub(in crate::item_art::body) fn keeled(
    on: Vec3,
    out: Vec3,
    along: Vec3,
    step: f32,
    size: f32,
) -> Vec<Triangle> {
    let along = (along - out * along.dot(out)).normalize_or(Vec3::Z);
    let side = out.cross(along);
    let at = |x: f32, y: f32, z: f32| {
        on + (side * x * 0.42 * size + along * z * 0.52 + out * y * 0.3 * size) * step
    };
    let (front, back) = (
        [at(1.0, -0.2, 0.9), at(-1.0, -0.2, 0.9)],
        [at(1.0, -0.2, -0.7), at(-1.0, -0.2, -0.7)],
    );
    let (low, high) = (at(0.0, 0.25, 0.8), at(0.0, 1.0, -0.9));
    vec![
        outwards([front[0], back[0], high], side + out),
        outwards([front[0], high, low], side + out),
        outwards([front[1], back[1], high], out - side),
        outwards([front[1], high, low], out - side),
        outwards([back[0], back[1], high], -along),
    ]
}

/// Upright blades along the top of the tail, leaning back.
fn crests(line: &TailLine, step: f32) -> Vec<Triangle> {
    let mut blades = Vec::new();
    let mut blade = |share: f32, apart: f32, tall: f32, long: f32| {
        let oval = line.oval(share);
        let turn = 0.25 - apart / std::f32::consts::TAU;
        let foot = oval.point(turn);
        let up = (foot - oval.at).normalize_or(Vec3::Y);
        let side = up.cross(oval.along) * long * 0.2;
        let (front, back) = (
            foot - oval.along * long * 0.5 - up * tall * 0.2,
            foot + oval.along * long * 0.5 - up * tall * 0.2,
        );
        let tip = foot + oval.along * long * 0.42 + up * tall;
        for out in [side, -side] {
            blades.push(outwards([front, foot + out - up * tall * 0.2, tip], out));
            blades.push(outwards([foot + out - up * tall * 0.2, back, tip], out));
        }
    };
    for at in 0..DOUBLE {
        let t = at as f32 / DOUBLE as f32;
        blade(
            t * JOINED,
            0.62 * (1.0 - t * 0.75),
            step * (0.42 + 0.3 * t),
            step * 1.0,
        );
    }
    for at in 0..SINGLE {
        let t = at as f32 / SINGLE as f32;
        // Each on the middle line, so only half of it is on the left.
        let share = JOINED + 0.02 + t * (0.95 - JOINED);
        blade(share, 0.0, step * (0.85 - 0.45 * t), step * (1.0 - 0.3 * t));
    }
    blades
}
