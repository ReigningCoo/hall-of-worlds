//! An ooze and a slime: one smooth, uneven mass, an ooze's a slumping heap with folds
//! sagging down it, a slime's a puddle with a lobed edge; darker where it is thick, and
//! showing what it has caught, bubbles, bones and specks, dimmed as if a little way in.
//! It is drawn solid, as every model is (`common::ModelMaterial`).

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{Jelly, Layout};

use super::details::shade;
use super::laid::Laid;
use super::trunk::Axes;
use super::{Colours, Shaped, Triangle, limb_of};

mod caught;

/// Whether a body is drawn as one of jelly.
pub(super) fn is_jelly(layout: &Layout) -> bool {
    layout.parts.jelly != Jelly::None && layout.upper.is_none() && layout.frame().is_none()
}

/// Its shape: how high (in its height) and how wide (in its foot's half width) each row
/// is, the last closing over its top.
struct Mass {
    is: Jelly,
    axes: Axes,
    high: f32,
    half: f32,
    rows: &'static [[f32; 2]],
    corners: usize,
}

const OOZE: [[f32; 2]; 12] = [
    [0.0, 0.95],
    [0.03, 1.02],
    [0.08, 1.0],
    [0.14, 0.88],
    [0.21, 0.82],
    [0.33, 0.77],
    [0.47, 0.78],
    [0.62, 0.77],
    [0.76, 0.67],
    [0.88, 0.5],
    [0.965, 0.27],
    [1.0, 0.0],
];

const SLIME: [[f32; 2]; 8] = [
    [0.0, 0.93],
    [0.2, 0.99],
    [0.45, 0.95],
    [0.66, 0.84],
    [0.8, 0.66],
    [0.9, 0.46],
    [0.97, 0.23],
    [1.0, 0.0],
];

impl Mass {
    fn of(layout: &Layout) -> Self {
        let rings = &layout.spine.rings;
        let is = layout.parts.jelly;
        Mass {
            is,
            axes: Axes::of(layout),
            high: layout.spine.neck_base as f32,
            half: rings.iter().map(|ring| ring.half).max().unwrap_or(1) as f32,
            rows: match is {
                Jelly::Puddle => &SLIME,
                _ => &OOZE,
            },
            corners: 20,
        }
    }

    /// How wide and how high the outline is, `up` it from its foot (0) to its top (1), in
    /// its rows.
    fn row(&self, up: f32) -> [f32; 2] {
        let on = up.clamp(0.0, 1.0) * (self.rows.len() - 1) as f32;
        let from = (on as usize).min(self.rows.len() - 2);
        let (a, b) = (self.rows[from], self.rows[from + 1]);
        [0, 1].map(|of| a[of] + (b[of] - a[of]) * (on - from as f32))
    }

    /// The point this far round it, in turns, and `up` it.
    fn point(&self, place: Vec2) -> Vec3 {
        let [high, wide] = self.row(place.y);
        let round = place.x * TAU;
        let (uneven, lean) = match self.is {
            Jelly::Puddle => {
                let lobes = 0.075 * (3.0 * round + 0.6).sin() + 0.055 * (5.0 * round + 2.1).sin();
                (lobes - 0.09, Vec3::new(0.05, 0.0, 0.1) * high)
            }
            _ => {
                // Lobes at its foot, and folds that wander as they sag down it.
                let foot = (1.0 - high / 0.2).max(0.0);
                let lobes = 0.1 * (3.0 * round + 0.9).sin() + 0.07 * (5.0 * round + 2.6).sin();
                let folds = 0.1 * (3.0 * round + 6.0 * high).sin()
                    + 0.07 * (2.0 * round - 8.0 * high + 1.3).sin();
                let lean = Vec3::new(0.07 * (high * 5.0).sin(), 0.0, 0.16 * high * high);
                (lobes * foot + folds * (1.0 - foot) - 0.12 * foot, lean)
            }
        };
        let out = (Vec3::X * round.cos() + self.axes.front * round.sin()) * wide * (1.0 + uneven);
        self.axes.at(high * self.high) + (out + lean) * self.half
    }

    fn surface(&self) -> Laid<impl Fn(Vec2) -> Vec3 + '_> {
        Laid {
            point: |place| self.point(place),
            inside: self.axes.at(self.high * 0.2),
            step: Vec2::new(0.02, 0.02),
        }
    }
}

/// The mass in shades of its own colour.
pub(super) fn build(layout: &Layout) -> Shaped {
    let mass = Mass::of(layout);
    let last = mass.rows.len() - 1;
    let on = |row: usize, at: usize| {
        let up = row as f32 / last as f32;
        mass.point(Vec2::new(
            (at % mass.corners) as f32 / mass.corners as f32,
            up,
        ))
    };
    let mut faces: Vec<Triangle> = Vec::new();
    for row in 0..last {
        for at in 0..mass.corners {
            let ([a, b], [c, d]) = (
                [at, at + 1].map(|at| on(row, at)),
                [at, at + 1].map(|at| on(row + 1, at)),
            );
            faces.push([a, c, b]);
            if row + 1 < last {
                faces.push([b, c, d]);
            }
        }
    }
    let mut body = Shaped::default();
    body.add_smooth(faces);
    // Limbs of the body it is changing from or into.
    let mut others = Vec::new();
    for limb in layout.limbs() {
        limb_of(&mut others, layout, limb);
    }
    body.add_hard(others);
    body
}

/// What it has caught.
pub(super) fn details(details: &mut Shaped, layout: &Layout, colours: &Colours) {
    let mass = Mass::of(layout);
    caught::build(details, &mass, colours.skin);
}

/// A colour seen this much through the jelly.
fn through(jelly: [u8; 3], colour: [u8; 3], share: f32) -> [u8; 3] {
    std::array::from_fn(|at| {
        (f32::from(jelly[at]) + (f32::from(colour[at]) - f32::from(jelly[at])) * share) as u8
    })
}

#[cfg(test)]
mod tests;
