//! Hard outlines along a line, whole or cut into plates that overlap towards the tail:
//! each plate a smooth surface of its own, its back edge standing a little over the
//! front of the next, as on an ant's gaster or a scorpion's back.

use bevy::prelude::*;

use super::super::Shaped;
use super::super::curve::through_rows;
use super::super::laid::Laid;
use super::super::ovals::{Oval, through};
use super::{Made, Paint};

/// An outline along the body: each row how far along it is, then its half width, how far
/// up and how far down it goes and how far it is raised, in shares of `size` (across,
/// up and along).
#[derive(Clone, Debug)]
pub(super) struct Outline {
    pub(super) rows: Vec<[f32; 5]>,
    pub(super) from: Vec3,
    pub(super) size: Vec3,
    /// How flat it is underneath: 0 round, 1 a box's.
    pub(super) flat: f32,
}

/// How finely an outline is cut: rings along it (or along each plate) and corners round.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fine(pub(super) usize, pub(super) usize);

/// How far a plate stands over the next at its back edge, as a share of its size, and how
/// far the next goes on under it, as a share of its length.
const LIP: f32 = 0.055;
const UNDER: f32 = 0.22;

impl Outline {
    pub(super) fn new(rows: &[[f32; 5]], from: Vec3, size: Vec3) -> Self {
        Outline {
            rows: rows.to_vec(),
            from,
            size,
            flat: 0.0,
        }
    }

    pub(super) fn flat(self, flat: f32) -> Self {
        Outline { flat, ..self }
    }

    /// Where it begins (at its back) and ends.
    pub(super) fn ends(&self) -> [f32; 2] {
        [self.rows[0][0], self.rows[self.rows.len() - 1][0]]
    }

    /// Its oval this far along, this many times as big.
    fn oval(&self, along: f32, big: f32) -> Oval {
        let [_, half, up, down, raised] = through_rows(&self.rows, along);
        let at = self.from + Vec3::new(0.0, raised * self.size.y, along * self.size.z);
        Oval {
            up: up * self.size.y * big,
            down: down * self.size.y * big,
            flat: self.flat,
            ..Oval::new(at, Vec3::Z, Vec3::Y, half * self.size.x * big, 1.0)
        }
    }

    /// The whole of it as one surface, closed at both ends.
    pub(super) fn whole(&self, Fine(rings, corners): Fine) -> Shaped {
        let [back, front] = self.ends();
        let ovals: Vec<Oval> = (0..=rings)
            .map(|at| {
                // Closer together at the ends, where it rounds off.
                let t = at as f32 / rings as f32;
                let t = t + (t * 2.0 * std::f32::consts::PI).sin() * -0.08;
                self.oval(back + (front - back) * t, 1.0)
            })
            .collect();
        through(&ovals, corners, None, [true, true])
    }

    /// It in plates between these places along it, from back to front.
    pub(super) fn plates(&self, cuts: &[f32], Fine(rings, corners): Fine) -> Shaped {
        let mut plates = Shaped::default();
        for (plate, pair) in cuts.windows(2).enumerate() {
            let [back, front] = [pair[0], pair[1]];
            let foremost = plate + 2 == cuts.len();
            let under = if foremost {
                0.0
            } else {
                (front - back) * UNDER
            };
            let ovals: Vec<Oval> = (0..=rings)
                .map(|at| {
                    let t = at as f32 / rings as f32;
                    // Over the next behind, in under the one in front.
                    let over = LIP * (1.0 - t).powi(3);
                    let tucked = if foremost { 0.0 } else { LIP * t.powi(3) };
                    self.oval(back + (front + under - back) * t, 1.0 + over - tucked)
                })
                .collect();
            plates.add_shaped(through(&ovals, corners, None, [true, foremost]));
        }
        plates
    }

    /// Its surface by how far along it and how far round, in turns from its left side
    /// over its back.
    pub(super) fn surface(&self) -> Laid<impl Fn(Vec2) -> Vec3 + '_> {
        let [back, front] = self.ends();
        Laid {
            point: move |place: Vec2| self.oval(place.x.clamp(back, front), 1.0).point(place.y),
            inside: self.from,
            step: Vec2::new((front - back) * 0.004, 0.01),
        }
    }
}

/// How wide the skin between two plates is, along it, how far off the shell in shares of
/// its depth, and how far down either side it shows, in turns from the top.
const BAND: f32 = 0.011;
const OFF: f32 = 0.04;
const DOWN: f32 = 0.27;

impl Made {
    /// The softer skin showing pale where one plate goes under the next.
    pub(super) fn bands(&mut self, shell: &Outline, cuts: &[f32]) {
        const STEPS: usize = 5;
        let surface = shell.surface();
        let mut left = Vec::new();
        for edge in &cuts[1..cuts.len() - 1] {
            let round: Vec<Vec2> = (0..=STEPS)
                .map(|at| Vec2::new(edge - BAND, 0.25 - DOWN * at as f32 / STEPS as f32))
                .collect();
            left.extend(surface.strip(&round, |_| shell.size.z * BAND, shell.size.y * OFF));
        }
        self.paint_both(left, Paint::Towards([176, 128, 82], 0.32));
    }
}

/// A tapering tube along a curve, closed at both ends: each place its middle, half width
/// and half height, `top` its upper side.
pub(super) fn tube(path: &[(Vec3, f32, f32)], top: Vec3, corners: usize) -> Shaped {
    let last = path.len() - 1;
    let ovals: Vec<Oval> = (0..=last)
        .map(|at| {
            let along = path[(at + 1).min(last)].0 - path[at.saturating_sub(1)].0;
            let (middle, across, high) = path[at];
            Oval::new(middle, along, top, across, high)
        })
        .collect();
    through(&ovals, corners, None, [true, true])
}

/// A point this far (0 to 1) along a smooth curve through these.
pub(super) fn on_curve(points: &[Vec3], share: f32) -> Vec3 {
    let last = points.len() as isize - 1;
    let along = share.clamp(0.0, 1.0) * last as f32;
    let from = (along as isize).min(last - 1);
    let t = along - from as f32;
    // On past either end as it was going.
    let at = |at: isize| match at {
        ..0 => points[0] * 2.0 - points[1],
        _ if at > last => points[last as usize] * 2.0 - points[last as usize - 1],
        _ => points[at as usize],
    };
    let [a, b, c, d] = [from - 1, from, from + 1, from + 2].map(at);
    (b * 2.0
        + (c - a) * t
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t
        + (b * 3.0 - a - c * 3.0 + d) * t * t * t)
        * 0.5
}
