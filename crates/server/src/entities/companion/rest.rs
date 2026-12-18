//! Resting at The Way Inn (companions' home plan PR 1, Claude's suggestion
//! to confirm): a companion kept or waiting in its owner's rooms heals to
//! full, gets up if it was knocked out, and is no longer shaken.

use shared::id::Id;
use shared::vitals::{Points, Vital};

use crate::ServerWorld;
use crate::storage::SiteId;

impl ServerWorld {
    /// Rests companion `id` on level `place`: its Health full, up and calm.
    /// Whether it is there.
    pub(crate) fn rest_companion(&mut self, place: (SiteId, u32), id: Id, tick: u64) -> bool {
        let Some(population) = self.populations.0.get_mut(&place) else {
            return false;
        };
        let Some(mob) = (population.mobs.iter_mut()).find(|mob| mob.id == id) else {
            return false;
        };
        let limits = mob.limits();
        (mob.vitals).restore(Vital::Health, Points(u32::MAX), limits, tick);
        if let Some(tie) = mob.companion.as_mut() {
            tie.out = false;
            tie.shaken = None;
        }
        true
    }
}
