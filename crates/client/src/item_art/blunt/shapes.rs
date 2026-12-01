//! Shapes blunt weapons are built from beyond the ranged kit's: hafts with
//! flat sides, spikes standing out of a head, chain links and studs. The
//! picture's plane is x (across) and y (along, the head up), z towards the
//! camera, all in millimetres.

use bevy::prelude::*;
use shared::blunt::Section;
use std::f32::consts::{PI, TAU};

use super::super::ranged::model::{Model, STUFFS, Stuff};

/// How many sides a haft of this section has.
pub(super) fn sides(section: Section) -> usize {
    match section {
        Section::Round => 10,
        Section::Square => 4,
        Section::Hexagonal => 6,
        Section::Octagonal => 8,
    }
}

/// The radius of something round with this cross-section, in mm².
pub(super) fn radius_of(girth: u16) -> f32 {
    (f32::from(girth.max(10)) / PI).sqrt()
}

/// A straight piece with flat sides along y at `x`: heights and radii, its
/// corners turned by half a side so a square shows an edge to the camera.
pub(super) fn prism(model: &mut Model, stuff: Stuff, x: f32, path: &[(f32, f32)], sides: usize) {
    let rings: Vec<Vec<Vec3>> = path
        .iter()
        .map(|&(y, radius)| {
            (0..sides)
                .map(|side| {
                    let angle = (side as f32 + 0.5) / sides as f32 * TAU;
                    Vec3::new(x + angle.cos() * radius, y, angle.sin() * radius)
                })
                .collect()
        })
        .collect();
    model.loft(stuff, &rings);
}

/// A ring round the haft at height `y`: a band, a ferrule's lip, a carving.
pub(super) fn band(model: &mut Model, stuff: Stuff, y: f32, radius: f32, high: f32) {
    prism(
        model,
        stuff,
        0.0,
        &[(y - high / 2.0, radius), (y + high / 2.0, radius)],
        10,
    );
}

/// Spikes standing out of a ball at `centre`: three rows of them round it.
pub(super) fn spikes(model: &mut Model, stuff: Stuff, centre: Vec3, radius: f32, long: f32) {
    let base = (radius * 0.28).max(3.0);
    for (up, count) in [(-0.6f32, 5), (0.0, 7), (0.6, 5)] {
        for at in 0..count {
            let around = at as f32 / count as f32 * TAU + up;
            let out = Vec3::new(up.cos() * around.cos(), up.sin(), up.cos() * around.sin());
            let from = centre + out * radius * 0.85;
            model.cone(stuff, from, centre + out * (radius + long), base);
        }
    }
}

/// Studs on a club's thick end: short rows of round heads round it.
pub(super) fn studs(model: &mut Model, stuff: Stuff, from: f32, to: f32, radius: f32) {
    let rows = ((to - from) / (radius * 0.7)).clamp(2.0, 8.0) as usize;
    for row in 0..rows {
        let y = from + (to - from) * (row as f32 + 0.5) / rows as f32;
        for at in 0..6 {
            let around = (at as f32 + row as f32 * 0.5) / 6.0 * TAU;
            let out = Vec3::new(around.cos(), 0.0, around.sin());
            let size = (radius * 0.18).max(2.5);
            model.ball(
                stuff,
                Vec3::new(0.0, y, 0.0) + out * radius,
                Vec3::splat(size),
            );
        }
    }
}

/// A chain of links from one point to another, each link turned a quarter
/// from the last, as real chain lies.
pub(super) fn chain(model: &mut Model, stuff: Stuff, from: Vec3, to: Vec3, wire: f32) {
    let link = (wire * 5.0).max(8.0);
    let length = from.distance(to);
    let count = (length / link).ceil().max(1.0) as usize;
    let along = (to - from).normalize_or(Vec3::Y);
    let side = if along.z.abs() > 0.9 {
        Vec3::X
    } else {
        Vec3::Z
    };
    for at in 0..count {
        let middle = from + along * (length * (at as f32 + 0.5) / count as f32);
        let flat = if at % 2 == 0 { side } else { along.cross(side) };
        let across = along.cross(flat).normalize_or(Vec3::X) * (link * 0.3);
        let half = along * (length / count as f32 * 0.55);
        let corners = [
            middle - half,
            middle + across,
            middle + half,
            middle - across,
            middle - half,
        ];
        for pair in corners.windows(2) {
            model.bar(stuff, pair[0], pair[1], wire / 2.0);
        }
    }
}

/// A coil lying in the picture's plane: `turns` rings a little apart.
pub(super) fn coil(
    model: &mut Model,
    stuff: Stuff,
    centre: Vec3,
    radius: f32,
    cord: f32,
    turns: u8,
) {
    for turn in 0..turns {
        let shift = Vec3::new(turn as f32 * cord * 0.9, turn as f32 * cord * 0.6, 0.0);
        model.hoop(stuff, centre + shift, radius, cord, cord);
    }
}

/// Another model's triangles added to this one, turned and then moved.
pub(super) fn merge(model: &mut Model, other: Model, turn: Quat, shift: Vec3) {
    for (stuff, triangles) in STUFFS.iter().zip(other.triangles) {
        let moved = triangles.into_iter().map(|t| t.map(|p| turn * p + shift));
        model.triangles[*stuff as usize].extend(moved);
    }
}
