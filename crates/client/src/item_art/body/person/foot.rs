//! A bare foot, on from the leg by what a body stands on: a person's, its rings leaning
//! over from the ankle until they are upright along the foot, inside the room shoes are
//! made round (`item_art/foot_shape.rs`), then toes; raised on its toes with claws
//! (`clawed.rs`); hooves or a bird's toes at the end of the leg.

use std::f32::consts::TAU;

use bevy::prelude::*;
use shared::body::{Feet, Layout, Limb};

use super::super::{Shaped, legs, point, shank};
use super::oval::POINTS;
use super::tube::tube;
use crate::item_art::foot_shape::FootShape;
use crate::item_art::hand::Ends;

mod clawed;
mod hairy;
mod horny;

pub(in crate::item_art::body) use hairy::feet_hair;
pub(in crate::item_art::body) use horny::horny;

/// How much of the room shoes are made round a foot fills.
const FILLS: f32 = 0.95;
/// How far along the foot its toes begin, inside it, and where it ends round them.
const TOES_FROM: f32 = 0.73;
const TOES_AT: f32 = 0.81;
/// Each toe from the big one: how far towards the inside its middle is and how thick it
/// is, as shares of half the foot's width, and how far along the foot it reaches.
const TOES: [[f32; 3]; 5] = [
    [0.53, 0.27, 0.985],
    [0.15, 0.17, 0.985],
    [-0.14, 0.16, 0.96],
    [-0.41, 0.15, 0.925],
    [-0.66, 0.15, 0.88],
];

/// One leg's foot.
pub(super) struct BareFoot<'a> {
    layout: &'a Layout,
    leg: &'a Limb,
    pub(super) ankle: Vec3,
    radius: f32,
    /// Big for its body (`hairy.rs`).
    big: bool,
}

/// A ring round a foot, from its top to its underside and this far to its sides.
struct Slice {
    top: Vec3,
    under: Vec3,
    half: f32,
}

impl Slice {
    /// Its points in step with an oval's round the leg, none under the ground.
    fn points(&self) -> [Vec3; POINTS] {
        let (middle, up) = ((self.top + self.under) / 2.0, (self.top - self.under) / 2.0);
        std::array::from_fn(|at| {
            let (sin, cos) = (at as f32 / POINTS as f32 * TAU).sin_cos();
            let place = middle + Vec3::X * cos * self.half + up * sin;
            place.with_y(place.y.max(0.0))
        })
    }
}

impl<'a> BareFoot<'a> {
    pub(super) fn of(layout: &'a Layout, leg: &'a Limb, ends: Ends) -> Self {
        let radius = leg.bones[1].map_or(0.0, |lower| lower.end_radius as f32);
        Self {
            layout,
            leg,
            ankle: point(layout.joints(leg)[2]),
            radius,
            big: hairy::are_big(layout, ends),
        }
    }

    pub(super) fn shape(&self) -> FootShape {
        let (long, broad) = match self.big {
            true => (hairy::LONG, hairy::BROAD),
            false => (1.0, 1.0),
        };
        let foot = self.leg.foot as f32 * long;
        FootShape {
            heel: self.ankle.z - (foot / 4.0).floor(),
            toes: self.ankle.z + (foot * 0.75).floor(),
            ankle: self.ankle.y,
            half: FootShape::half_of(self.radius) * broad,
        }
    }

    /// The rings on from the leg's last to where the foot is closed; none where the leg
    /// itself ends in it.
    pub(super) fn rings(&self, shod: bool) -> Vec<[Vec3; POINTS]> {
        let slices = match self.layout.parts.feet {
            Feet::Plantigrade => self.flat(shod),
            Feet::Digitigrade => self.raised(shod),
            Feet::Hooves => self.pastern(),
            _ => Vec::new(),
        };
        slices.iter().map(Slice::points).collect()
    }

    /// A person's foot, from the ankle round the heel and on to its toes.
    fn flat(&self, shod: bool) -> Vec<Slice> {
        let shape = self.shape();
        let (x, high, half) = (self.ankle.x, self.ankle.y, shape.half * FILLS);
        let at = |share: f32, y: f32| Vec3::new(x, y, shape.along(share));
        let ankle = |out: f32, y: f32| Vec3::new(x, y, self.ankle.z + self.radius * out);
        let mut slices = vec![
            Slice {
                top: ankle(1.02, high * 0.92),
                under: ankle(-1.18, high * 0.6),
                half: half * 0.74,
            },
            Slice {
                top: at(0.45, high * 0.82),
                under: at(if shod { 0.08 } else { 0.03 }, high * 0.3),
                half: half * 0.75,
            },
            Slice {
                top: at(0.53, high * 0.72),
                under: at(if shod { 0.12 } else { 0.075 }, 0.0),
                half: half * 0.77,
            },
        ];
        // Leaning no more: straight up and down.
        let ends: &[(f32, f32)] = match shod {
            true => &[(0.72, 1.0), (0.88, 0.95), (0.93, 0.9)],
            // Lower where the toes begin, as high as they are.
            false => &[(0.7, 0.96), (TOES_AT, 0.76)],
        };
        for &(share, up) in ends {
            let [wide, top, under] = shape.sides(share);
            let top = top * up;
            // Up off the front of a shoe's sole.
            let under = if shod && share > 0.8 {
                high * 0.14
            } else {
                under
            };
            slices.push(Slice {
                top: at(share, top * FILLS),
                under: at(share, under),
                half: wide * FILLS,
            });
        }
        slices
    }

    /// The slope from the ankle down into a hoof.
    fn pastern(&self) -> Vec<Slice> {
        let end = shank::person_hoof(&mut Vec::new(), self.ankle, self.radius);
        let thick = self.radius * 0.88;
        [0.45, 1.0]
            .map(|share| {
                let middle = self.ankle.lerp(end, share);
                Slice {
                    top: middle + Vec3::new(0.0, -0.12, 1.0) * thick,
                    under: middle - Vec3::new(0.0, -0.12, 1.0) * thick,
                    half: thick,
                }
            })
            .into()
    }

    /// Its toes, if they show.
    pub(super) fn toes(&self, body: &mut Shaped, shod: bool) {
        match self.layout.parts.feet {
            _ if shod => {}
            Feet::Plantigrade => self.flat_toes(body),
            Feet::Digitigrade => self.raised_toes(body),
            Feet::Hooves => {}
            Feet::Talons => self.talons(body),
            Feet::Webbed => {
                let mut foot = Vec::new();
                legs::foot(&mut foot, self.layout, self.leg);
                body.add_smooth(foot);
            }
        }
    }

    fn flat_toes(&self, body: &mut Shaped) {
        let shape = self.shape();
        let half = shape.half * FILLS;
        let inside = -self.ankle.x.signum();
        for [across, thick, reach] in TOES {
            let thick = thick * half;
            let long = shape.toes - shape.heel;
            let at = |share: f32, up: f32| {
                let x = self.ankle.x + inside * across * half;
                Vec3::new(x, thick * up, shape.along(share))
            };
            let tip = reach - thick * 0.25 / long;
            let path = [
                (at(TOES_FROM, 1.3), thick),
                (at(TOES_AT + (tip - TOES_AT) * 0.45, 1.12), thick),
                (at(tip - thick * 0.45 / long, 0.88), thick * 0.84),
            ];
            tube::<5>(body, &path, Vec3::X, at(reach, 0.8));
        }
    }
}
