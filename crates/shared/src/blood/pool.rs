//! The blood on one level: spots added from harm, merging when close, and
//! forgotten once faded.

use serde::{Deserialize, Serialize};

use super::spot::BloodSpot;
use crate::spot::Spot;
use crate::vitals::Points;

/// The most spots a level keeps: past it, the one fading soonest goes.
pub const MOST_SPOTS: usize = 512;

/// Every spot of blood on a level.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blood {
    spots: Vec<BloodSpot>,
}

impl Blood {
    /// Blood from this much harm at `at`, `now`: merged into a spot already
    /// very near (`BloodSpot::near`), else a new spot. Nothing for no harm.
    /// The one call for anything that spills blood (blows, and bleeding
    /// later).
    pub fn spill(&mut self, at: Spot, harm: Points, now: u64) {
        if harm == Points::ZERO {
            return;
        }
        let new = BloodSpot::from_harm(at, harm, now);
        let near = self
            .spots
            .iter_mut()
            .filter(|spot| !spot.faded(now) && spot.near(&new))
            .min_by_key(|spot| (spot.at.x - at.x).pow(2) + (spot.at.y - at.y).pow(2));
        match near {
            Some(spot) => spot.merge(&new, now),
            None => {
                if self.spots.len() >= MOST_SPOTS
                    && let Some(soonest) =
                        (0..self.spots.len()).min_by_key(|&index| self.spots[index].left(now))
                {
                    self.spots.swap_remove(soonest);
                }
                self.spots.push(new);
            }
        }
    }

    /// Forgets the spots faded by `now`; whether any were.
    pub fn age(&mut self, now: u64) -> bool {
        let before = self.spots.len();
        self.spots.retain(|spot| !spot.faded(now));
        self.spots.len() != before
    }

    /// The spots kept.
    pub fn spots(&self) -> &[BloodSpot] {
        &self.spots
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.spots.is_empty()
    }
}
