//! A body of jelly (Bestiary plan PR 14): no head, no neck and no limbs, only
//! a trunk standing upright on the ground, its rings round and thickest at
//! the foot. An ooze's (`COLUMN`) stands tall, narrowing to a rounded top; a
//! slime's (`PUDDLE`) spreads wide and low, a lens barely off the ground.
//! The client wobbles it (`Parts::jelly`).

use super::super::Parts;
use super::super::layout::{Head, Layout, MAX_LIMBS, Neck, Spine, Station};
use super::super::rings::{RINGS, Ring};

/// A mass of jelly's measurements, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mass {
    /// How tall it stands.
    pub height: i32,
    /// Its half width at the foot (round, as deep as wide).
    pub base: i32,
}

/// How wide each ring is beside the foot's, in hundredths, from the ground up.
pub(super) type Profile = [i32; RINGS];

/// An ooze's: broad at the foot, a waist, a rounded top.
pub(super) const COLUMN: Profile = [100, 92, 82, 74, 70, 68, 66, 60, 46, 22];

/// A slime's: a lens, flat on the ground, rising gently to its middle.
pub(super) const PUDDLE: Profile = [100, 99, 97, 93, 87, 79, 68, 54, 36, 14];

fn share(value: i32, hundredths: i32) -> i32 {
    value * hundredths / 100
}

impl Mass {
    /// Its layout: an upright trunk from the ground to its top, shaped by
    /// `profile`, with nothing on it.
    pub fn layout(&self, profile: &Profile, parts: Parts) -> Layout {
        let last = (RINGS - 1) as i32;
        let rings = std::array::from_fn(|at| {
            let half = share(self.base, profile[at]);
            Ring::round(self.height * at as i32 / last, (half, half))
        });
        let station = |at: usize| {
            let half = share(self.base, profile[at]);
            Station {
                along: self.height * at as i32 / last,
                half: (half, half),
            }
        };
        Layout {
            spine: Spine {
                base: [0, 0, 0],
                pitch: 0,
                hips: station(0),
                waist: station(4),
                chest: station(7),
                shoulders: self.height * 7 / last,
                neck_base: self.height,
                rings,
            },
            neck: Neck {
                length: 0,
                radius: 0,
                pitch: 0,
            },
            head: Head {
                length: 0,
                half: (0, 0),
                shape: None,
            },
            limbs: [None; MAX_LIMBS],
            parts,
            upper: None,
        }
    }
}
