//! What is on a reptile's head: its eyes, nostrils, the line of its mouth, and a
//! crocodile's teeth.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{HEAD_RINGS, HeadShape, Layout};

use super::super::details::{Face, on_both, outwards, shade};
use super::super::{Colours, HeadAxes, Shaped, Triangle, coat_colour, dragons};
use super::eye::{self, Eye};
use super::kinds::{Is, Kind};

const DARK: [u8; 3] = [26, 22, 18];
const TOOTH: [u8; 3] = [226, 218, 192];

/// A reptile's head: places on it are along from the back of its skull, up and across,
/// in its length.
pub(in crate::item_art::body) struct Head {
    axes: HeadAxes,
    back: f32,
    pub(in crate::item_art::body) long: f32,
}

impl Head {
    pub(in crate::item_art::body) fn of(layout: &Layout, shape: &HeadShape) -> Self {
        let back = shape.rings[0].along as f32;
        Head {
            axes: HeadAxes::of(layout, shape),
            back,
            long: (shape.rings[HEAD_RINGS - 1].along as f32 - back).max(1.0),
        }
    }

    pub(in crate::item_art::body) fn at(&self, [along, up, across]: [f32; 3]) -> Vec3 {
        let long = self.long;
        (self.axes).at(self.back + along * long, up * long, across * long)
    }

    /// The same as a direction.
    pub(in crate::item_art::body) fn way(&self, way: [f32; 3]) -> Vec3 {
        (self.at(way) - self.at([0.0; 3])).normalize_or(Vec3::Y)
    }
}

/// Where a mouth's line runs: along and up at its corner, halfway and at the nose.
fn mouth(is: Is) -> [[f32; 2]; 3] {
    match is {
        Is::Crocodile => [[0.2, 0.01], [0.6, -0.008], [0.93, 0.0]],
        Is::Dragon => [[0.24, -0.035], [0.62, -0.02], [0.94, -0.012]],
        Is::Lizard => [[0.3, -0.01], [0.65, -0.006], [0.88, -0.004]],
        Is::Tortoise => [[0.36, -0.045], [0.7, -0.05], [0.88, -0.04]],
    }
}

pub(super) fn build(details: &mut Shaped, layout: &Layout, face: &Face, colours: &Colours) {
    let coat = coat_colour(layout, colours);
    let kind = Kind::of(layout);
    let Some(shape) = super::head_shape(layout) else {
        return;
    };
    let head = Head::of(layout, &shape);
    let line = mouth(kind.is);
    let at = |t: f32| {
        // A curve through all three.
        let [a, b, c] = line.map(Vec2::from);
        a * (1.0 - t) * (1.0 - 2.0 * t) + b * 4.0 * t * (1.0 - t) + c * t * (2.0 * t - 1.0)
    };
    details.add_smooth(on_both(strip(&head, face, &at)));
    details.paint(DARK);
    if matches!(kind.is, Is::Crocodile | Is::Dragon) {
        details.add_hard(on_both(teeth(&head, face, &at)));
        details.paint(TOOTH);
    }
    let (place, size, up) = match kind.is {
        Is::Crocodile => ([0.955, 0.03, 0.03], 0.012, 1.0),
        Is::Dragon => ([0.96, 0.05, 0.03], 0.018, 0.5),
        Is::Lizard => ([0.8, 0.02, 0.02], 0.014, 0.35),
        Is::Tortoise => ([0.84, 0.05, 0.03], 0.018, 0.1),
    };
    let way = head.way([0.15, up, 0.7]);
    details.add_smooth(on_both(nostril(
        face,
        head.at(place),
        way,
        size * head.long,
    )));
    details.paint(DARK);
    let (place, way, size, iris) = match kind.is {
        Is::Crocodile => ([0.325, 0.128, 0.1], [0.25, 0.4, 1.0], 0.034, [206, 168, 60]),
        Is::Dragon => (
            [0.45, 0.07, 0.06],
            [0.4, 0.12, 1.0],
            0.045,
            dragons::colours(colours, coat).eyes,
        ),
        Is::Lizard => ([0.44, 0.075, 0.05], [0.3, 0.22, 1.0], 0.047, [196, 132, 44]),
        Is::Tortoise => ([0.52, 0.09, 0.05], [0.4, 0.2, 1.0], 0.062, [58, 44, 30]),
    };
    let spot = face.on(head.at(place), head.way(way));
    let eye = Eye {
        at: spot.at,
        out: spot.out,
        ahead: head.way([1.0, 0.0, 0.0]),
        half: size * head.long,
        iris,
        lids: shade(coat, 0.5),
        slit: matches!(kind.is, Is::Crocodile | Is::Dragon),
    };
    eye::build(details, &eye);
}

/// The dark line of the mouth, just off the skin.
fn strip(head: &Head, face: &Face, at: &impl Fn(f32) -> Vec2) -> Vec<Triangle> {
    const STEPS: usize = 9;
    const HALF: f32 = 0.007;
    let rows: Vec<[Vec3; 2]> = (0..=STEPS)
        .map(|step| {
            let t = step as f32 / STEPS as f32;
            let on = at(t);
            let half = HALF * (0.35 + 0.65 * (t * 4.0).min(1.0));
            [half, -half].map(|half| {
                let from = head.at([on.x, on.y + half, 0.0]);
                let way = head.way([0.0, 0.0, 1.0]);
                face.on(from, way).off(head.long * 0.006)
            })
        })
        .collect();
    (rows.windows(2))
        .flat_map(|pair| {
            let ([a, b], [c, d]) = (pair[0], pair[1]);
            [[a, b, d], [a, d, c]].map(|face| outwards(face, head.way([0.5, 0.0, 1.0])))
        })
        .collect()
}

/// Down over the lower jaw from the upper, and up between them from it.
fn teeth(head: &Head, face: &Face, at: &impl Fn(f32) -> Vec2) -> Vec<Triangle> {
    const TEETH: usize = 13;
    let mut teeth = Vec::new();
    for tooth in 0..TEETH * 2 {
        let t = 0.2 + 0.72 * tooth as f32 / (TEETH * 2 - 1) as f32;
        let on = at(t);
        // Longest where the jaw swells and by the nose.
        let long = 0.02 + 0.014 * (t * 17.0).sin().abs();
        let down = if tooth % 2 == 0 { -1.0 } else { 0.8 };
        let place = |along: f32, up: f32, off: f32| {
            let from = head.at([on.x + along, on.y + up, 0.0]);
            face.on(from, head.way([0.0, 0.0, 1.0]))
                .off(off * head.long)
        };
        let root = -0.004 * down;
        let [a, b] = [-0.009, 0.009].map(|along| place(along, root, 0.004));
        let tip = place(0.0, long * down, 0.007);
        let out = place(0.0, long * down * 0.3, 0.013);
        for face in [[a, out, tip], [b, out, tip]] {
            teeth.push(outwards(face, head.way([0.0, 0.0, 1.0])));
        }
    }
    teeth
}

fn nostril(face: &Face, from: Vec3, way: Vec3, size: f32) -> Vec<Triangle> {
    let spot = face.on(from, way);
    let (along, square) = spot.along(face.way(0.0, 0.0, 1.0));
    let rim = |at: usize| {
        let (sin, cos) = (at as f32 / 5.0 * TAU).sin_cos();
        spot.off(size * 0.4) + (along * cos * 1.3 + square * sin * 0.8) * size
    };
    (1..4)
        .map(|at| outwards([rim(0), rim(at), rim(at + 1)], spot.out))
        .collect()
}
