//! A reptile's markings, by where a place is along it and round it: a pale underside from
//! the chin to the tip of the tail, dark bands across the back and tail, and a monitor's
//! rows of pale spots, closing into rings down its tail.

use bevy::prelude::*;
use shared::body::Layout;
use shared::sheet::Marks;

use super::super::marks::noise;
use super::super::neck_curve::NeckCurve;
use super::super::trunk::{self, Axes};
use super::{Head, TailLine, head_shape};

/// How far below the middle the pale underside begins, in how high it is there.
const BELLY: f32 = -0.32;
/// How far apart bands are, rows of spots, and rings round a spotted one's tail, in the
/// trunk's length.
const BANDS: f32 = 0.15;
const SPOTS: f32 = 0.1;
const RINGS: f32 = 0.2;
/// How far apart spots are round the body, in radians, and how big they are in that.
const ROUND: f32 = 0.7;
const SPOT: f32 = 0.31;

pub(in crate::item_art::body) struct Places<'a> {
    layout: &'a Layout,
    tail: Option<TailLine>,
    neck: NeckCurve,
    head: Option<Head>,
    long: f32,
}

/// Where a place is on it.
struct Place {
    /// Along it from the hips, in the trunk's length.
    along: f32,
    /// How far up from the middle it is, in how high it is there.
    up: f32,
    /// How far round from the top, in radians.
    round: f32,
    on: On,
}

#[derive(PartialEq)]
enum On {
    Body,
    Tail,
    Head,
    Leg,
}

impl<'a> Places<'a> {
    pub(in crate::item_art::body) fn of(layout: &'a Layout) -> Self {
        Places {
            layout,
            tail: TailLine::of(layout),
            neck: NeckCurve::of(layout),
            head: head_shape(layout).map(|shape| Head::of(layout, &shape)),
            long: (layout.spine.neck_base as f32).max(1.0),
        }
    }

    fn place(&self, at: Vec3) -> Place {
        let axes = Axes::of(self.layout);
        let rings = &self.layout.spine.rings;
        let along = trunk::along(self.layout, at);
        let (middle, across, high, on) = match &self.tail {
            Some(tail) if along < rings[1].along as f32 => {
                let oval = tail.oval(tail.share(at).max(0.0));
                (oval.at, oval.across, oval.up, On::Tail)
            }
            _ if along > rings[rings.len() - 1].along as f32 => {
                let share = self.neck.share(at).clamp(0.0, 1.0);
                let thick = self.layout.neck.radius as f32 * 1.2;
                (self.neck.at(share), thick, thick, On::Body)
            }
            _ => {
                let ring = trunk::ring_at(rings, along);
                let high = (ring.belly + ring.back) as f32 / 2.0;
                let middle = trunk::middle_of(&axes, &ring);
                (middle, ring.half as f32, high, On::Body)
            }
        };
        let up = (at.y - middle.y) / high.max(1.0);
        let head = (self.head.as_ref()).filter(|head| {
            let from = at - head.at([0.12, 0.0, 0.0]);
            // Near it: hands under a long neck (a wyvern's) stand as far forwards.
            from.dot(head.way([1.0, 0.0, 0.0])) > 0.0 && from.length() < head.long * 1.5
        });
        let (up, on) = match head {
            Some(head) => {
                // Its line runs up from the neck's to the mouth.
                let from = (at - head.at([0.0; 3])) / head.long;
                let back = from.dot(head.way([1.0, 0.0, 0.0]));
                let mouth = from.dot(head.way([0.0, 1.0, 0.0])) * 5.0;
                let share = ((back - 0.12) / 0.3).clamp(0.0, 1.0);
                let up = (up - BELLY) * (1.0 - share) + mouth * share;
                (up, On::Head)
            }
            None if at.x.abs() > across * 0.97 + 4.0 => (up, On::Leg),
            None => (up, on),
        };
        Place {
            along: along / self.long,
            up,
            round: (at.x / across.max(1.0)).atan2(up),
            on,
        }
    }

    pub(in crate::item_art::body) fn marked(&self, marks: &Marks, at: Vec3) -> bool {
        let place = self.place(at);
        let belly = marks.belly
            && match place.on {
                On::Head => place.up < 0.0,
                On::Leg => false,
                On::Body | On::Tail => place.up < BELLY,
            };
        belly || marks.stripes && self.banded(&place, at) || marks.spots && spotted(&place)
    }

    /// Ragged bands, narrowing down the sides.
    fn banded(&self, place: &Place, at: Vec3) -> bool {
        let wide = match place.on {
            On::Head | On::Leg => return false,
            On::Tail => 0.5,
            On::Body => 0.5 * (1.0 - place.round.abs() / 2.1),
        };
        let wave = noise(at / (self.long * 0.07), 7) - 0.5;
        (place.along / BANDS + wave * 0.45).rem_euclid(1.0) < wide
    }
}

/// Rows of spots, each between two of the last's.
fn spotted(place: &Place) -> bool {
    if place.on == On::Tail && place.along < -0.22 {
        return (place.along / RINGS).rem_euclid(1.0) < 0.42;
    }
    let row = (place.along / SPOTS).floor();
    let along = place.along / SPOTS - row - 0.5;
    if matches!(place.on, On::Head | On::Leg) || place.up < -0.55 {
        return false;
    }
    let round = place.round / ROUND + if row.rem_euclid(2.0) < 1.0 { 0.5 } else { 0.0 };
    let round = round - round.floor() - 0.5;
    along * along + round * round < SPOT * SPOT
}
