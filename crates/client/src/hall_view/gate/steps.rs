//! The stepped stones a jamb stands on and carries: a plinth at its foot and
//! a cap where the arch springs, each a stack of rings round the jamb.

use bevy::prelude::*;

use super::detail::Detail;
use super::profile::SPRING;
use super::{GateModel, STONE};

/// How far a plinth stands out past the jamb.
pub(super) const REACH: f32 = 0.03;

/// How far out from the jamb a ring is, and how high.
type Ring = (f32, f32);

/// The foot: a tall step and a lower one on it, their top edges bevelled.
const PLINTH: [Ring; 6] = [
    (REACH, 0.0),
    (REACH, 0.105),
    (REACH - 0.012, 0.117),
    (0.014, 0.117),
    (0.014, 0.16),
    (0.0, 0.174),
];

/// The cap: a thin course under a prouder one.
const CAP: [Ring; 7] = [
    (0.0, SPRING - 0.062),
    (0.01, SPRING - 0.052),
    (0.01, SPRING - 0.03),
    (0.026, SPRING - 0.022),
    (0.026, SPRING + 0.012),
    (0.016, SPRING + 0.02),
    (0.0, SPRING + 0.02),
];

/// Both from far off, one step each.
const FAR_PLINTH: [Ring; 3] = [(REACH, 0.0), (REACH, 0.117), (0.0, 0.174)];
const FAR_CAP: [Ring; 4] = [
    (0.0, SPRING - 0.062),
    (0.026, SPRING - 0.022),
    (0.026, SPRING + 0.02),
    (0.0, SPRING + 0.02),
];

pub(super) fn plinth(detail: Detail) -> &'static [Ring] {
    match detail {
        Detail::Near => &PLINTH,
        Detail::Far => &FAR_PLINTH,
    }
}

pub(super) fn cap(detail: Detail) -> &'static [Ring] {
    match detail {
        Detail::Near => &CAP,
        Detail::Far => &FAR_CAP,
    }
}

/// The faces between rings, each round a jamb `half` across and through, with
/// its middle at `middle`.
pub(super) fn build(model: &mut GateModel, middle: f32, half: Vec2, rings: &[Ring]) {
    let corners = |&(out, y): &Ring| {
        let (x, z) = (half.x + out, half.y + out);
        [(-x, z), (x, z), (x, -z), (-x, -z)].map(|(x, z)| Vec3::new(middle + x, y, z))
    };
    for pair in rings.windows(2) {
        let (below, above) = (corners(&pair[0]), corners(&pair[1]));
        for side in 0..4 {
            let next = (side + 1) % 4;
            let quad = [below[side], below[next], above[next], above[side]];
            let normal = (quad[1] - quad[0])
                .cross(quad[3] - quad[0])
                .normalize_or_zero();
            // Its sides go through the gate; its front and back face along it.
            let stone = if side % 2 == 1 {
                super::unrolled(quad, Vec2::X * normal.x.signum())
            } else {
                quad.map(super::in_stone)
            };
            model.smooth_quad(quad, [normal; 4], stone, STONE);
        }
    }
}
