//! A player's spell under way as the wilderness's live area they are in
//! becomes another (`entities::keep_wild_areas`): it goes on there.

use super::super::Client;
use crate::entities::one_map;

impl Client {
    /// Their spell goes on in the population they are in now, if that is of
    /// the map it was begun on.
    pub(crate) fn spell_follows(&mut self) {
        let now = self.visit.as_ref().map(|visit| visit.population());
        let cast = self.casting.running.as_mut();
        let was = cast.and_then(|cast| cast.place.as_mut());
        if let (Some(now), Some(was)) = (now, was)
            && one_map(*was, now)
        {
            *was = now;
        }
    }
}

#[cfg(test)]
mod tests;
