//! How high a flyer flies and how fast it beats its wings, by its size: a bird or a bat a
//! set way over the ground, anything on four legs (a dragon) as many times its own height
//! as leaves its wings room to beat.

use shared::flight::Flight;

use crate::common::Rig;

/// How high a small flyer flies, in the model's millimetres (first guesses).
pub(in crate::animation) const HIGH: f32 = 1500.0;
pub(super) const LOW: f32 = 500.0;
/// How quickly it rises or settles: the share of the way left gone a second.
const EASE: f32 = 3.0;
/// Its wing beats a second.
const BEATS: f32 = 4.0;

/// A large one's, by how high its hips are.
const LARGE_HIGH: f32 = 2.2;
const LARGE_LOW: f32 = 1.0;
const LARGE_EASE: f32 = 1.5;
/// How high the hips are of one beating its wings as often as a small one, and the
/// fewest beats a second.
const QUICK: f32 = 360.0;
const SLOWEST: f32 = 0.8;

/// How one body flies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::animation) struct Manner {
    pub(in crate::animation) high: f32,
    pub(super) low: f32,
    pub(super) ease: f32,
    pub(super) beats: f32,
    /// On four legs, with wings beside them or none: it glides between its beats.
    pub(super) large: bool,
}

impl Manner {
    pub(in crate::animation) fn of(rig: &Rig) -> Self {
        let small = Self {
            high: HIGH,
            low: LOW,
            ease: EASE,
            beats: BEATS,
            large: false,
        };
        let hips = rig.joints.first().map_or(0.0, |trunk| trunk.from.y);
        if !(rig.winds || super::beside::has_any(rig)) || hips <= 0.0 {
            return small;
        }
        Self {
            high: (hips * LARGE_HIGH).max(HIGH),
            low: (hips * LARGE_LOW).max(LOW),
            ease: LARGE_EASE,
            beats: (BEATS * QUICK / hips).clamp(SLOWEST, BEATS),
            large: true,
        }
    }

    /// The height it is going to now.
    pub(super) fn height(&self, flight: Option<Flight>) -> f32 {
        match flight {
            Some(Flight::High) => self.high,
            Some(Flight::Low) => self.low,
            Some(Flight::Landed) | None => 0.0,
        }
    }
}
