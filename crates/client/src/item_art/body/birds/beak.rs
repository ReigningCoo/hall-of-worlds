//! A bird's beak: on from its skull, tapering to a point that hooks down over its lower
//! half on a hunter, or a water bird's broad flat bill, each as its kind's
//! (`kinds.rs`); the lower half darker, so its gape shows.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{HeadShape, Layout};

use super::super::{HeadAxes, Shaped, Triangle, blob, details, details::Face, loft, skin};
use super::kinds::{Beak, Kind};

/// Points round it.
const ROUND: usize = 8;
/// How far along it each ring of it is: the first within the skull.
const STEPS: [f32; 7] = [-0.25, 0.0, 0.22, 0.45, 0.68, 0.86, 1.0];
/// A flat bill's top, underside and half width at each, in its depth and width.
const FLAT: [[f32; 3]; 7] = [
    [0.7, 0.6, 0.7],
    [1.0, 0.8, 0.85],
    [0.76, 0.72, 0.9],
    [0.52, 0.62, 0.98],
    [0.36, 0.54, 1.08],
    [0.26, 0.48, 1.0],
    [-0.1, 0.3, 0.45],
];

/// Where a beak leaves the skull, in the head's measures, and how long the head is.
fn root(shape: &HeadShape) -> (f32, f32, f32) {
    let brow = &shape.rings[skin::skull_rings(shape) - 1];
    let long = shape.rings[shape.rings.len() - 1].along as f32 / 0.78;
    let middle = (brow.back - brow.belly) as f32 / 2.0;
    (brow.along as f32, middle, long)
}

/// How far a flat bill's knob or a beak goes, how high its top and underside are and its
/// half width there.
fn ring(beak: &Beak, at: usize) -> [f32; 3] {
    if beak.flat {
        let [top, under, wide] = FLAT[at];
        return [top * beak.deep, -under * beak.deep, wide * beak.wide];
    }
    let t = STEPS[at].max(0.0);
    let tip = -beak.hook * beak.deep;
    // The more it hooks, the later its ridge falls.
    let top = tip + (beak.deep - tip) * (1.0 - t.powf(1.25 + beak.hook));
    let under = -beak.deep * 0.75 * (1.0 - t * 0.75);
    let under = if t > 0.9 { under.min(tip) } else { under };
    let wide = beak.wide * (1.0 - t).powf(0.7).max(0.1);
    let sunk = if at == 0 { 0.8 } else { 1.0 };
    [
        top.max(under + beak.deep * 0.04) * sunk,
        under * sunk,
        wide * sunk,
    ]
}

pub(super) fn build(details: &mut Shaped, layout: &Layout, shape: &HeadShape, face: &Face) {
    let axes = HeadAxes::of(layout, shape);
    let beak = &Kind::of(layout).beak;
    let (from, middle, long) = root(shape);
    // Out of the skin, where a thick neck has more of it before the skull.
    let skin = axes
        .local(face.on(face.inside(0.2), face.way(0.0, 0.0, 1.0)).at)
        .0;
    let from = from.max(skin - long * 0.05);
    let rings: Vec<Vec<Vec3>> = (STEPS.iter().enumerate())
        .map(|(at, step)| {
            let [top, under, wide] = ring(beak, at).map(|size| size * long);
            // A little nose down.
            let along = step * beak.long * long;
            let middle = middle + (top + under) / 2.0 - along * 0.08;
            (0..ROUND)
                .map(|point| {
                    let (sin, cos) = (point as f32 / ROUND as f32 * TAU).sin_cos();
                    axes.at(from + along, middle + (top - under) / 2.0 * sin, wide * cos)
                })
                .collect()
        })
        .collect();
    let mut faces = Vec::new();
    loft(&mut faces, &rings);
    let piece = faces.clone();
    details.add_smooth(piece);
    let gape = |along: f32| {
        let at = STEPS
            .iter()
            .rposition(|step| step * beak.long * long <= along);
        let [top, under, _] = ring(beak, at.unwrap_or(0)).map(|size| size * long);
        middle + top.min(0.0).max(under * 0.25) - along * 0.08
    };
    for face in &faces {
        let (along, up, _) = axes.local(face.iter().sum::<Vec3>() / 3.0);
        let along = along - from;
        let share = along / (beak.long * long);
        let colour = match (beak.cere, share) {
            (Some(cere), share) if share < 0.24 => cere,
            (_, share) if share > 0.8 => beak.tip,
            _ => beak.colour,
        };
        let lower = up < gape(along) - beak.deep * long * 0.12 && share < 0.8;
        details.colours.push(match lower {
            true => details::shade(colour, 0.74),
            false => colour,
        });
    }
    if layout.parts.knob > 0 && beak.flat {
        let knob = layout.parts.knob as f32;
        let up = middle + beak.deep * long * 0.75 + knob * 0.2;
        let mut lump: Vec<Triangle> = Vec::new();
        blob(
            &mut lump,
            axes.at(from + beak.long * long * 0.1, up, 0.0),
            Vec3::new(knob * 0.5, knob * 0.6, knob * 0.7),
        );
        details.add_smooth(lump);
        details.paint(beak.cere.unwrap_or(beak.colour));
    }
}
