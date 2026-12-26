//! The mouldings a gate's frame is made of, as one cut through it: rails from
//! the opening's edge out over the front, across the outside and back in over
//! the back, each carried round the arch and down the jambs (`frame`).

use bevy::prelude::*;
use shared::hall::GateDesign;

use super::detail::Detail;
use super::outline::{angle, crossing, outline};
use super::profile::top;
use super::{BAND, BEAD, Rgb, STONE};

/// How wide the frame is beside and over the opening's widest.
pub(super) const FRAME: f32 = 0.24;
/// The rune band's edges, as far outside the opening, between its two beads.
pub(super) const BAND_FROM: f32 = 0.05;
pub(super) const BAND_TO: f32 = 0.2;
/// How far its face stands from the frame's middle.
pub(super) const BAND_FACE: f32 = 0.108;
/// The same of the body, and of the outermost order, which stands proudest.
const BODY: f32 = 0.104;
pub(super) const PROUD: f32 = 0.13;
/// How wide a gold bead is, and how far it stands out.
const BEAD_WIDE: f32 = 0.014;
const BEAD_FACE: f32 = 0.121;
/// How far a bevelled edge is cut back.
const BEVEL: f32 = 0.012;

/// A curve a rail follows: the opening's edge or the frame's outline, so far
/// outside it.
#[derive(Clone, Copy)]
enum Curve {
    Opening(f32),
    Outline(f32),
}

/// One rail: its curve, how far from the frame's middle it is (behind it if
/// negative), and the colour of the face from it to the next rail, over the
/// arch (the jambs are all stone).
pub(super) struct Rail {
    curve: Curve,
    pub(super) z: f32,
    pub(super) colour: Rgb,
}

/// The rails in order round the cut: every face between two of them, carried
/// from left to right over the arch, looks outwards.
pub(super) fn rails(detail: Detail) -> Vec<Rail> {
    let front = match detail {
        Detail::Near => near(),
        Detail::Far => far(),
    };
    let rail = |curve, z, colour| Rail { curve, z, colour };
    let back = (0..front.len()).rev().map(|i| {
        // A face's colour is its first rail's, so the back's come one on.
        let colour = if i == 0 { STONE } else { front[i - 1].2 };
        rail(front[i].0, -front[i].1, colour)
    });
    front
        .iter()
        .map(|&(curve, z, colour)| rail(curve, z, colour))
        .chain(back)
        .collect()
}

/// The front's rails: curve, depth and colour, from the opening outwards.
fn near() -> Vec<(Curve, f32, Rgb)> {
    use self::Curve::{Opening, Outline};
    let (inner, outer) = (BAND_FROM - BEAD_WIDE, BAND_TO + BEAD_WIDE);
    vec![
        // A roll round the opening, then the body.
        (Opening(0.0), BODY - 0.012, STONE),
        (Opening(0.014), BODY + 0.012, STONE),
        (Opening(0.028), BODY, STONE),
        // The band between its beads.
        (Outline(inner), BODY, BEAD),
        (Outline(inner + BEAD_WIDE / 2.0), BEAD_FACE, BEAD),
        (Outline(BAND_FROM), BAND_FACE, BAND),
        (Outline(BAND_TO), BAND_FACE, BEAD),
        (Outline(BAND_TO + BEAD_WIDE / 2.0), BEAD_FACE, BEAD),
        // The outermost order.
        (Outline(outer), BAND_FACE, STONE),
        (Outline(outer), PROUD, STONE),
        (Outline(FRAME - BEVEL), PROUD, STONE),
        (Outline(FRAME), PROUD - BEVEL, STONE),
    ]
}

/// The same from far off: the body, the band and its beads, and the outermost
/// order, without rolls, bevels or the edge between the last two.
fn far() -> Vec<(Curve, f32, Rgb)> {
    use self::Curve::{Opening, Outline};
    vec![
        (Opening(0.0), BODY, STONE),
        (Outline(BAND_FROM - BEAD_WIDE), BODY, BEAD),
        (Outline(BAND_FROM), BAND_FACE, BAND),
        (Outline(BAND_TO), BAND_FACE, BEAD),
        (Outline(BAND_TO + BEAD_WIDE), BAND_FACE, STONE),
        (Outline(FRAME), PROUD, STONE),
    ]
}

/// How far round the arch the frame has points: at each of the opening's own,
/// and at the corners of the outlines; at every other one round a curve seen
/// from far off.
pub(super) fn ways_round(design: GateDesign, detail: Detail) -> Vec<f32> {
    let square = super::outline::is_square(design);
    let every = if detail == Detail::Far && !square {
        2
    } else {
        1
    };
    let edge = top(design).into_iter().step_by(every);
    let mut ways: Vec<f32> = edge.map(angle).collect();
    if square {
        for rail in rails(detail) {
            if let Curve::Outline(grow) = rail.curve {
                ways.extend(outline(design, grow).into_iter().map(angle));
            }
        }
    }
    ways.sort_by(|a, b| b.total_cmp(a));
    ways.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    ways
}

impl Rail {
    /// Its points over the arch, at each of `ways`, relative to `(0, SPRING)`.
    pub(super) fn over(&self, design: GateDesign, ways: &[f32]) -> Vec<Vec2> {
        match self.curve {
            Curve::Outline(grow) => {
                let curve = outline(design, grow);
                ways.iter().map(|&way| crossing(&curve, way)).collect()
            }
            Curve::Opening(out) => {
                let (edge, band) = (top(design), outline(design, BAND_FROM - BEAD_WIDE));
                ways.iter()
                    .map(|&way| {
                        // Not over the bead, where a lobe comes near it.
                        let at = crossing(&edge, way);
                        let most = crossing(&band, way).length().max(at.length());
                        Vec2::from_angle(way) * (at.length() + out).min(most)
                    })
                    .collect()
            }
        }
    }
}
