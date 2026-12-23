//! Pushes out and in of a face's skin, each strongest at one place and fading round it.

use bevy::prelude::*;
use shared::gender::Gender;

/// One on the left side of the face, the same on the right.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bump {
    /// Where, in degrees round from the front and up.
    pub(super) at: (f32, f32),
    /// How far round it goes that way and that.
    pub(super) wide: (f32, f32),
    /// Towards the left, up and to the front, in shares of the head's half sizes.
    pub(super) by: [f32; 3],
}

pub(super) const fn bump(at: (f32, f32), wide: (f32, f32), by: [f32; 3]) -> Bump {
    Bump { at, wide, by }
}

/// How far these push a place.
pub(super) fn pushed(bumps: &[Bump], (turn, rise): (f32, f32)) -> Vec3 {
    (bumps.iter())
        .map(|bump| {
            let round = (turn - bump.at.0) / bump.wide.0;
            let up = (rise - bump.at.1) / bump.wide.1;
            let mut by = Vec3::from(bump.by) * (-round * round - up * up).exp();
            // The middle of the face stays there.
            by.x *= (turn / 6.0).min(1.0);
            by
        })
        .sum()
}

/// A brow over the eyes, a longer nose and a squarer chin.
const MAN: [Bump; 4] = [
    bump((20.0, 8.0), (18.0, 6.0), [0.0, 0.0, 0.045]),
    bump((0.0, -12.0), (9.0, 9.0), [0.0, 0.0, 0.045]),
    bump((14.0, -50.0), (12.0, 9.0), [0.06, 0.0, 0.045]),
    bump((38.0, -24.0), (14.0, 10.0), [-0.02, 0.0, -0.02]),
];

/// A smaller nose and chin, and rounder cheeks.
const WOMAN: [Bump; 3] = [
    bump((0.0, -14.0), (9.0, 8.0), [0.0, 0.0, -0.02]),
    bump((12.0, -50.0), (14.0, 9.0), [-0.03, 0.0, -0.01]),
    bump((38.0, -14.0), (14.0, 9.0), [0.02, 0.0, 0.015]),
];

pub(super) fn of_sex(sex: Gender) -> &'static [Bump] {
    match sex {
        Gender::Male => &MAN,
        Gender::Female => &WOMAN,
        Gender::Neutral => &[],
    }
}
