//! A serpent (Bestiary plan PR 13): no limbs, a long round trunk lying along
//! the ground from the tail's root to the neck, a short neck carrying the head
//! just off the ground, and the tail (`Parts::tail`) trailing behind. Its rings
//! all rest on the ground, thickest a little behind the middle and tapering to
//! both ends, so the client can bend the body into a wave (`Parts::slither`).

use super::super::Parts;
use super::super::layout::{Layout, MAX_LIMBS, Spine, Station};
use super::super::measured_heads::MeasuredHead;
use super::super::rings::{RINGS, Ring};
use super::build::{head, neck};

/// A serpent's measurements, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Serpent {
    /// The trunk's length, from the tail's root to the neck.
    pub body: i32,
    /// The trunk's half width and half depth where it is thickest.
    pub girth: (i32, i32),
    /// The neck's length, its lean forwards from upright in degrees (90 level,
    /// less raising the head) and its radius where it meets the head.
    pub neck: (i32, i32, i32),
    /// The head, as a beast's (`Fourfoot::head`).
    pub head: (i32, i32, &'static MeasuredHead),
}

/// How thick each ring is beside the thickest, in hundredths, from the tail's
/// root to the neck.
const TAPER: [i32; RINGS] = [62, 76, 88, 96, 100, 100, 96, 88, 76, 62];

fn share(value: i32, hundredths: i32) -> i32 {
    value * hundredths / 100
}

impl Serpent {
    /// Its layout: a level trunk resting on the ground, centred on its middle,
    /// with no limbs.
    pub fn layout(&self, parts: Parts) -> Layout {
        let (across, deep) = self.girth;
        let station = |along: i32, hundredths: i32| Station {
            along,
            half: (share(across, hundredths), share(deep, hundredths)),
        };
        let last = (RINGS - 1) as i32;
        let rings = std::array::from_fn(|at| {
            let thick = TAPER[at];
            // Every ring's underside on the ground, its top lower as it thins.
            Ring {
                along: self.body * at as i32 / last,
                half: share(across, thick),
                belly: deep,
                back: share(2 * deep, thick) - deep,
            }
        });
        Layout {
            spine: Spine {
                base: [0, deep, -self.body / 2],
                pitch: 90,
                hips: station(0, TAPER[0]),
                waist: station(share(self.body, 40), 100),
                chest: station(share(self.body, 75), 95),
                shoulders: share(self.body, 90),
                neck_base: self.body,
                rings,
            },
            neck: neck(self.neck),
            head: head(self.head),
            limbs: [None; MAX_LIMBS],
            parts,
            upper: None,
        }
    }
}
