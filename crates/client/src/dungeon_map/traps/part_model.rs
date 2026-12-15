//! Puzzle parts' models (trap puzzles plan PR 4), On or Off: a lever and a
//! wheel standing on a wall's face (+z out of it, y from the floor in
//! front), a floor stone lying on its cell. A lever is up when On and down
//! when Off; a wheel's red handle is at the top when Off and turned to the
//! right when On; a floor stone stands proud when Off and sinks when On.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;
use shared::trap::{PartKind, PartState};

use super::super::CELL_SIZE;
use super::super::decor::{Model, srgb};
use super::safety_model::WALL_HEIGHT;

const C: f32 = CELL_SIZE;

/// Half a floor stone's width.
pub(super) const STONE_HALF: f32 = C * 0.3;

pub(super) fn build(model: &mut Model, kind: PartKind, now: PartState) {
    let on = now == PartState::On;
    match kind {
        PartKind::Lever => lever(model, on),
        PartKind::Wheel => wheel(model, on),
        PartKind::FloorStone => stone(model, on),
    }
}

fn lever(model: &mut Model, up: bool) {
    let (iron, wood) = (srgb(0.32, 0.32, 0.34), srgb(0.45, 0.3, 0.18));
    let mid = WALL_HEIGHT;
    model.block(
        Vec3::new(-0.06 * C, mid - 0.16 * C, 0.0),
        Vec3::new(0.06 * C, mid + 0.16 * C, 0.03 * C),
        iron,
    );
    // A slot the handle moves along.
    model.inlay(
        Vec3::new(-0.015 * C, mid - 0.13 * C, 0.03 * C),
        Vec3::new(0.015 * C, mid + 0.13 * C, 0.035 * C),
        srgb(0.05, 0.05, 0.05),
    );
    let tip = if up { 0.18 } else { -0.18 };
    let (from, to) = (
        Vec3::new(0.0, mid, 0.03 * C),
        Vec3::new(0.0, mid + tip * C, 0.16 * C),
    );
    model.stick((from, to), C * 0.035, wood);
    model.ball(to, Vec3::splat(C * 0.07), srgb(0.6, 0.12, 0.08));
}

fn wheel(model: &mut Model, turned: bool) {
    let (iron, wood) = (srgb(0.32, 0.32, 0.34), srgb(0.5, 0.34, 0.2));
    let middle = Vec3::new(0.0, WALL_HEIGHT, 0.1 * C);
    let out = Quat::from_rotation_x(FRAC_PI_2);
    model.cylinder(
        Vec3::new(0.0, WALL_HEIGHT, 0.05 * C),
        (C * 0.03, 0.1 * C),
        out,
        iron,
    );
    model.cylinder(middle, (C * 0.045, 0.04 * C), out, iron);
    let radius = 0.17 * C;
    let rim = |i: usize| {
        let a = i as f32 * TAU / 8.0;
        middle + Vec3::new(a.sin(), a.cos(), 0.0) * radius
    };
    for i in 0..8 {
        model.stick((rim(i), rim(i + 1)), C * 0.035, wood);
        if i % 2 == 0 {
            model.stick((middle, rim(i)), C * 0.025, wood);
        }
    }
    // The handle: at the top when Off, a quarter turn right when On.
    let handle = if turned { rim(2) } else { rim(0) };
    model.ball(handle, Vec3::splat(C * 0.075), srgb(0.6, 0.12, 0.08));
}

fn stone(model: &mut Model, sunk: bool) {
    let (stone, gap) = (srgb(0.6, 0.58, 0.54), srgb(0.08, 0.07, 0.06));
    let half = STONE_HALF;
    // The dark gap round it in the floor.
    model.inlay(
        Vec3::new(-half - 0.03 * C, 0.0, -half - 0.03 * C),
        Vec3::new(half + 0.03 * C, 0.006 * C, half + 0.03 * C),
        gap,
    );
    let top = if sunk { 0.012 } else { 0.07 };
    model.block(
        Vec3::new(-half, -0.02 * C, -half),
        Vec3::new(half, top * C, half),
        stone,
    );
    // A carved mark on its top, so it reads as a thing to work.
    let mark = srgb(0.32, 0.3, 0.28);
    let y = top * C;
    model.inlay(
        Vec3::new(-0.12 * C, y, -0.025 * C),
        Vec3::new(0.12 * C, y + 0.004 * C, 0.025 * C),
        mark,
    );
    model.inlay(
        Vec3::new(-0.025 * C, y, -0.12 * C),
        Vec3::new(0.025 * C, y + 0.004 * C, 0.12 * C),
        mark,
    );
}
