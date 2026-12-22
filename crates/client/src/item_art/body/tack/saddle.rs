//! A saddle: a blanket, a leather seat raised at both ends with flaps down its sides,
//! a girth beneath, and flapped saddlebags behind; round a dromedary's hump, a pack
//! frame (`frame.rs`) with the bags hanging from it instead of a seat.

use bevy::prelude::*;
use shared::body::Layout;

use super::fit::Fit;
use super::place::{Place, on_back};
use super::sheet::{Sheet, rows};
use super::strap::Round;
use super::{Hold, Parts, Stuff, frame, satchel};

/// Where it goes on a plain back.
const USUAL: [f32; 2] = [0.5, 0.75];

/// Along the seat from behind, in shares of it, and how high it stands there, in shares
/// of the back's half width.
const SEAT: [(f32, f32); 7] = [
    (0.0, 0.42),
    (0.08, 0.4),
    (0.24, 0.16),
    (0.5, 0.12),
    (0.76, 0.16),
    (0.93, 0.36),
    (1.0, 0.38),
];

pub(super) fn build(parts: &mut Parts, fit: &Fit, layout: &Layout) {
    let place = on_back(layout, USUAL);
    let thick = fit.long * 0.012;
    let blanket = Sheet {
        rows: &rows::<8>([place.from - 0.025, place.to + 0.02]),
        down: 0.72,
        thick,
        over: 0.0,
        open: place.hump,
    };
    blanket.build(parts.of(Stuff::Cloth, Hold::Trunk), fit);
    // How far up the sides the girth goes: to under the blanket or the flaps.
    let mut up = 0.2;
    if let Some(hump) = place.hump {
        up = 0.5;
        frame::build(parts, fit, &place, hump, thick);
        bags(parts, fit, place.middle(), 0.15, thick * 2.5);
    } else if layout.parts.humps > 1 {
        // No room behind the seat: over its flaps.
        seat(parts, fit, &place, thick);
        bags(parts, fit, place.middle(), 0.1, thick * 1.8);
    } else {
        seat(parts, fit, &place, thick);
        let behind = place.from - 0.12;
        let over = Sheet {
            rows: &rows::<2>([behind - 0.045, behind + 0.045]),
            down: 0.75,
            thick,
            over: 0.0,
            open: None,
        };
        over.build(parts.of(Stuff::Dark, Hold::Trunk), fit);
        bags(parts, fit, behind, 0.1, thick * 0.4);
    }
    let girth = Round::trunk(fit, place.middle() + 0.02);
    let leather = parts.of(Stuff::Dark, Hold::Trunk);
    girth.strap(leather, fit, [fit.long * 0.04, thick * 0.5], up);
}

/// The seat and the flaps under it.
fn seat(parts: &mut Parts, fit: &Fit, place: &Place, thick: f32) {
    let long = place.to - place.from;
    let leather = parts.of(Stuff::Leather, Hold::Trunk);
    let flaps = Sheet {
        rows: &rows::<4>([place.from + long * 0.3, place.to - long * 0.12]),
        down: 1.08,
        thick: thick * 0.7,
        over: thick,
        open: None,
    };
    flaps.build(leather, fit);
    // Lower on a short one, as between two humps, whose slopes raise its ends.
    let half = fit.half(place.middle()).x.min(long * fit.long * 0.5);
    let seat = Sheet {
        rows: &SEAT.map(|(share, high)| (place.from + long * share, high * half)),
        down: 0.5,
        thick,
        over: thick * 1.7,
        open: None,
    };
    seat.build(leather, fit);
}

/// A bag either side, this far along the trunk and this long (half of it), as shares
/// of the trunk's length, `off` its sides.
fn bags(parts: &mut Parts, fit: &Fit, share: f32, long: f32, off: f32) {
    let (middle, trunk) = (fit.middle(share), fit.half(share));
    let half = Vec3::new(fit.long * long, trunk.y * 0.45, trunk.x * 0.24);
    let top = middle.y + trunk.y * 0.42;
    let near = [middle.z - half.x, middle.z + half.x];
    let beside = fit.beside([top - half.y * 2.0, top], near);
    for side in [-1.0, 1.0] {
        let at = Vec3::new(side * (beside + off + half.z), top, middle.z);
        satchel(parts, Hold::Trunk, at, Vec3::X * side, half);
    }
}
