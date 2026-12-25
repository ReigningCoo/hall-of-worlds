//! Shots in flight, and nets and lassos holding a mob, as the wilderness's
//! live areas change (`entities::keep_wild_areas`): they go on in whichever
//! one it is now.

use shared::spot::Spot;

use super::{InFlight, MobShots};
use crate::connections::Client;
use crate::entities::MobPlaces;
use crate::storage::SiteId;

impl InFlight {
    /// Flies on among those where it is now, if it is in the wilderness.
    fn follow(&mut self, over: impl Fn(Spot) -> Option<(SiteId, u32)>) {
        if self.place.0 == SiteId::Wilderness
            && let Some(now) = over(self.flight.at(self.along))
        {
            self.place = now;
        }
    }
}

impl Client {
    /// Their shots go on by where each is, and their holds by who is held.
    pub(crate) fn shots_follow(
        &mut self,
        mobs: &MobPlaces,
        over: impl Fn(Spot) -> Option<(SiteId, u32)>,
    ) {
        // Those they left flying on another world stay as they are.
        let on = self.world;
        for shot in (self.shooting.flying.iter_mut()).filter(|shot| shot.world == on) {
            shot.follow(&over);
        }
        for hold in (self.shooting.holds.iter_mut()).filter(|hold| hold.shot.world == on) {
            if let Some(&now) = mobs.get(&hold.on) {
                hold.shot.place = now;
            }
        }
    }
}

impl MobShots {
    /// Mobs' shots, as players' are.
    pub(crate) fn follow(&mut self, over: impl Fn(Spot) -> Option<(SiteId, u32)>) {
        for shot in &mut self.flying {
            shot.flight.follow(&over);
        }
    }
}

#[cfg(test)]
mod tests;
