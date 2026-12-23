//! What each people's and each sex's face has that a plain one has not: where the skin
//! is pushed out or in, how broad its jaw is, and how its eyes, brows, lips, ears,
//! tusks and hairline are. All of it shares and degrees, so it fits any head.

use bevy::prelude::*;
use shared::body::People;
use shared::gender::Gender;

mod bumps;
mod peoples;

use bumps::{Bump, pushed};

#[derive(Clone, Copy, Debug)]
pub(in crate::item_art) struct Features {
    /// How broad the jaw and chin are beside a plain one's.
    jaw: f32,
    /// The people's own pushes, and the sex's.
    bumps: [&'static [Bump]; 2],
    pub(in crate::item_art) eyes: Eyes,
    /// How thick the brows are, and how far they slope down towards the nose, in degrees.
    pub(in crate::item_art) brows: [f32; 2],
    /// How broad the mouth is and how full its lips.
    pub(in crate::item_art) lips: [f32; 2],
    pub(in crate::item_art) ears: Ears,
    /// How long and thick tusks are beside `Parts::tusks`.
    pub(in crate::item_art) tusks: f32,
    /// How many degrees higher the hair begins over the middle of the forehead, and at
    /// the temples.
    pub(in crate::item_art) hairline: [f32; 2],
    /// How broad a beard hanging from the chin is.
    pub(in crate::item_art) beard: f32,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::item_art) struct Eyes {
    /// How big they are.
    size: f32,
    /// How many degrees the outer corner is turned up.
    tilt: f32,
    pub(in crate::item_art) iris: [u8; 3],
    pub(in crate::item_art) white: [u8; 3],
}

#[derive(Clone, Copy, Debug)]
pub(in crate::item_art) struct Ears {
    /// How big they are, but for their tips.
    pub(in crate::item_art) size: f32,
    /// How long their tips are beside `Parts::ears`.
    pub(in crate::item_art) reach: f32,
    /// How many degrees further out from the head they stand.
    pub(in crate::item_art) out: f32,
    /// How far up their tips point: 0 level.
    pub(in crate::item_art) up: f32,
}

/// The middle of the left eye, which it grows from.
const EYE: Vec2 = Vec2::new(25.8, -2.0);

impl Eyes {
    /// Where a place on a plain face's left eye or its brow is on this one.
    pub(in crate::item_art) fn at(&self, (turn, rise): (f32, f32)) -> (f32, f32) {
        let from = (Vec2::new(turn, rise) - EYE) * self.size;
        let at = EYE + Vec2::from_angle(self.tilt.to_radians()).rotate(from);
        (at.x, at.y)
    }
}

impl Features {
    pub(super) fn of(people: People, sex: Gender) -> Self {
        let own = peoples::of(people);
        let man = match sex {
            Gender::Male => 1.0,
            Gender::Female => -1.0,
            Gender::Neutral => 0.0,
        };
        Features {
            jaw: own.jaw * (1.03 + 0.08 * man),
            bumps: [own.bumps[0], bumps::of_sex(sex)],
            eyes: Eyes {
                size: own.eyes.size * (1.0 - 0.05 * man),
                ..own.eyes
            },
            brows: [own.brows[0] * (1.05 + 0.3 * man), own.brows[1]],
            lips: [own.lips[0], own.lips[1] * (0.85 - 0.2 * man)],
            hairline: [
                own.hairline[0] + man,
                own.hairline[1] + 2.0 * man + if man > 0.0 { 2.0 } else { 0.0 },
            ],
            ..own
        }
    }

    /// Where a corner of a plain head at this place (degrees round and up) is on this
    /// one, in shares of its half sizes.
    pub(super) fn shape(&self, place: (f32, f32), plain: Vec3) -> Vec3 {
        let mut at = plain;
        // Broadest at the corners of the jaw, and none of it behind the ears.
        let low = ((-0.1 - at.y) / 0.45).clamp(0.0, 1.0);
        let ahead = ((at.z + 0.25) / 0.3).clamp(0.0, 1.0);
        at.x *= 1.0 + (self.jaw - 1.0) * low * ahead;
        at += self
            .bumps
            .iter()
            .map(|bumps| pushed(bumps, place))
            .sum::<Vec3>();
        // Below the middle, inside what hangs straight down round a head.
        let round = Vec2::new(at.x, at.z).length();
        if at.y < 0.0 && round > MOST && place.0 > 40.0 {
            at.x *= MOST / round;
            at.z *= MOST / round;
        }
        at
    }
}

/// How far out the side of a jaw may be.
const MOST: f32 = 1.02;

#[cfg(test)]
mod tests;
