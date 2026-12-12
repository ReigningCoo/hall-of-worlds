//! One spot of blood: where, how big, and when it was made and for how long,
//! in the server's action ticks.

use serde::{Deserialize, Serialize};

use crate::combat::DamageType;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::spot::Spot;
use crate::vitals::Points;

/// How long a point of harm's blood lasts: a minute.
pub const TICKS_PER_POINT: u64 = 60 * ACTION_TICKS_PER_SECOND as u64;

/// The longest a spot lasts: 30 minutes.
pub const MOST_LASTS: u64 = 30 * TICKS_PER_POINT;

/// Spots whose middles are closer than this, in units (240 a cell), merge.
pub const MERGE_UNITS: i64 = 20;

/// The widest a spot grows, as a radius in units: half a cell.
pub const MOST_RADIUS: u16 = 120;

/// The smallest spot, as a radius in units.
const LEAST_RADIUS: u16 = 6;

/// Whether harm of this type bleeds onto the ground: cuts and stabs do.
pub fn bleeds(damage: DamageType) -> bool {
    matches!(damage, DamageType::Cut | DamageType::Stab)
}

/// A spot of blood on a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BloodSpot {
    /// Its middle.
    pub at: Spot,
    /// Its radius, in units.
    pub size: u16,
    /// The action tick it was made (or last merged into).
    pub made: u64,
    /// How many ticks it lasts from `made`.
    pub lasts: u64,
}

impl BloodSpot {
    /// A spot from this much harm at `at`, made `now`: a minute a point (at
    /// most `MOST_LASTS`), 20 units across a point's area (`radius_for`).
    pub fn from_harm(at: Spot, harm: Points, now: u64) -> Self {
        let lasts = u64::from(harm.milli()) * TICKS_PER_POINT / 1000;
        Self {
            at,
            size: radius_for(harm),
            made: now,
            lasts: lasts.clamp(1, MOST_LASTS),
        }
    }

    /// The ticks it has left at `now` (0 once faded).
    pub fn left(&self, now: u64) -> u64 {
        (self.made + self.lasts).saturating_sub(now)
    }

    /// Whether it has faded away by `now`.
    pub fn faded(&self, now: u64) -> bool {
        self.left(now) == 0
    }

    /// Whether `other` is close enough to merge into this one.
    pub fn near(&self, other: &Self) -> bool {
        let (dx, dy) = (self.at.x - other.at.x, self.at.y - other.at.y);
        dx * dx + dy * dy < MERGE_UNITS * MERGE_UNITS
    }

    /// `other` merged into this one at `now`: it stays where it is, its time
    /// left and `other`'s added (up to `MOST_LASTS`), the areas added (up to
    /// `MOST_RADIUS`).
    pub fn merge(&mut self, other: &Self, now: u64) {
        let lasts = self.left(now) + other.left(now);
        self.made = now;
        self.lasts = lasts.clamp(1, MOST_LASTS);
        let area = u32::from(self.size).pow(2) + u32::from(other.size).pow(2);
        self.size = (area.isqrt() as u16).min(MOST_RADIUS);
    }
}

/// A spot's radius from its harm: 20 units for a point, growing with the
/// square root (its area by the harm), between `LEAST_RADIUS` and
/// `MOST_RADIUS`.
fn radius_for(harm: Points) -> u16 {
    // 400 square units a point: 20² for 1, about 63² for 10.
    let area = u64::from(harm.milli()) * 400 / 1000;
    (area.isqrt().min(u64::from(MOST_RADIUS)) as u16).max(LEAST_RADIUS)
}
