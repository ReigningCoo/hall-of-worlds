//! A snake's pattern, by how far along it a place is and how far round: a viper's zigzag
//! down its back with spots beside it, a python's blotches, bands across either, and a
//! belly in the markings' colour.

use bevy::prelude::*;
use shared::body::Layout;
use shared::sheet::Marks;

use super::super::marks::noise;
use super::super::reptiles::Head;
use super::super::trunk::{Axes, middle_of, ring_at};
use super::kinds::{self, Is, Kind};

/// How long a turn of the zigzag, a blotch and a band are, in how wide the body is.
const ZIGZAG: f32 = 1.15;
const BLOTCHES: f32 = 1.7;
const BANDS: f32 = 1.5;

pub(in crate::item_art::body) struct Places<'a> {
    layout: &'a Layout,
    kind: Kind,
    head: Option<Head>,
    /// How wide the body is at its widest.
    wide: f32,
}

impl<'a> Places<'a> {
    pub(in crate::item_art::body) fn of(layout: &'a Layout) -> Self {
        let rings = &layout.spine.rings;
        let wide = rings.iter().map(|ring| ring.half).max().unwrap_or(1).max(1);
        Places {
            layout,
            kind: Kind::of(layout),
            head: kinds::head_shape(layout).map(|shape| Head::of(layout, &shape)),
            wide: 2.0 * wide as f32,
        }
    }

    pub(in crate::item_art::body) fn marked(&self, marks: &Marks, at: Vec3) -> bool {
        if let Some(head) = &self.head {
            let from = (at - head.at([0.0; 3])) / head.long;
            let along = from.dot(head.way([1.0, 0.0, 0.0]));
            if along > 0.0 {
                return self.on_head(marks, along, from.dot(head.way([0.0, 1.0, 0.0])), from.x);
            }
        }
        let rings = &self.layout.spine.rings;
        let ring = ring_at(rings, at.z - Axes::of(self.layout).at(0.0).z);
        let middle = middle_of(&Axes::of(self.layout), &ring);
        let up = (at.y - middle.y) / ((ring.belly + ring.back) as f32 / 2.0).max(1.0);
        // How far round from the top, in the body's half widths.
        let round = (at.x / (ring.half as f32).max(1.0)).atan2(up);
        let along = at.z / self.wide;
        if up < -0.72 {
            return pale(marks);
        }
        let ragged = noise(at / (self.wide * 0.3), 5) - 0.5;
        if marks.stripes {
            let share = (along / BANDS + ragged * 0.12).rem_euclid(1.0);
            return share < 0.46 - round.abs() * 0.08;
        }
        if !(marks.spots || marks.rosettes) {
            return false;
        }
        match self.kind.is {
            Is::Viper => zigzag(along, round),
            Is::Python => blotched(along, round, ragged),
        }
    }

    /// From the eye back to the jaw, and an arrow or a V on the crown.
    fn on_head(&self, marks: &Marks, along: f32, up: f32, across: f32) -> bool {
        if marks.stripes || !(marks.spots || marks.rosettes) {
            return pale(marks) && up < -0.12;
        }
        let side = across.abs();
        let stripe = along < self.kind.eye + 0.04 && (up - 0.03 - along * 0.08).abs() < 0.05;
        let crown = up > 0.1
            && match self.kind.is {
                Is::Viper => (side - 0.3 + along * 0.45).abs() < 0.07 && along < 0.62,
                Is::Python => side < 0.17 - along * 0.16 && along < 0.9,
            };
        stripe || crown
    }
}

/// Whether its belly is marked: in a pale colour alone, not a dark pattern's.
fn pale(marks: &Marks) -> bool {
    marks.belly && !(marks.spots || marks.rosettes)
}

/// A wave from side to side down the middle of the back, with a spot in each of its
/// bends.
fn zigzag(along: f32, round: f32) -> bool {
    let turn = along / ZIGZAG;
    let wave = 1.0 - 4.0 * ((turn.rem_euclid(1.0)) - 0.5).abs();
    if (round - wave * 0.42).abs() < 0.31 {
        return true;
    }
    let half = (turn * 2.0 + 0.5).rem_euclid(1.0) - 0.5;
    Vec2::new(half * 0.9, round.abs() - 1.5).length() < 0.25
}

/// Big blotches over the back, uneven, with smaller ones down the sides between them.
fn blotched(along: f32, round: f32, ragged: f32) -> bool {
    let turn = along / BLOTCHES;
    let on = turn.rem_euclid(1.0) - 0.5;
    // Every other one leans over to the other side.
    let lean = if turn.rem_euclid(2.0) < 1.0 {
        0.16
    } else {
        -0.16
    };
    let saddle = Vec2::new(on / 0.37, (round - lean) / 0.92);
    if saddle.x.powi(4) + saddle.y.powi(4) < 1.0 + ragged * 0.9 {
        return true;
    }
    let between = (turn + 0.5).rem_euclid(1.0) - 0.5;
    Vec2::new(between / 0.24, (round.abs() - 1.45) / 0.42).length() < 1.0 + ragged * 0.5
}
