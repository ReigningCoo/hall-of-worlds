//! A floating body (Bestiary plan PR 16): a ball hovering clear of the ground,
//! with no neck, head or limbs, one great eye on its front (drawn by the
//! client, `Parts::floating`). Its spine stands upright from the ball's
//! underside at `hover`, so whatever reaches for it must reach that high.

use super::super::Parts;
use super::super::layout::{Head, Layout, MAX_LIMBS, Neck, Spine, Station};
use super::super::parts::NONE;
use super::super::rings::{RINGS, Ring};
use super::{Beast, Plan};

/// A floating body's measurements, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Orb {
    /// How high its underside hovers over the ground.
    pub hover: i32,
    /// How wide (and tall) the ball is.
    pub across: i32,
}

/// How wide each ring is beside the middle's, in hundredths, from the bottom
/// of the ball to its top: round, never quite closing to a point.
const ROUND: [i32; RINGS] = [18, 63, 83, 94, 99, 99, 94, 83, 63, 18];

impl Orb {
    /// Its layout: a round trunk from `hover` up, with nothing on it.
    pub fn layout(&self, parts: Parts) -> Layout {
        let last = (RINGS - 1) as i32;
        let half = |at: usize| self.across / 2 * ROUND[at] / 100;
        let along = |at: usize| self.across * at as i32 / last;
        let rings = std::array::from_fn(|at| Ring::round(along(at), (half(at), half(at))));
        let station = |at: usize| Station {
            along: along(at),
            half: (half(at), half(at)),
        };
        Layout {
            spine: Spine {
                base: [0, self.hover, 0],
                pitch: 0,
                hips: station(0),
                waist: station(4),
                chest: station(7),
                shoulders: along(7),
                neck_base: self.across,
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

/// A floating eye: a ball about 70 cm across, hovering a metre off the
/// ground, about as high as a person's chest. No sexes.
pub(super) const FLOATING_EYE: Beast = Beast {
    name: "Floating eye",
    plan: Plan::Floating(Orb {
        hover: 1000,
        across: 700,
    }),
    parts: Parts {
        floating: true,
        ..NONE
    },
    sexes: None,
};
