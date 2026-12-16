//! What its owner and their group are shown of a companion down the left of
//! their screens (`crate::companions`): its Health and Mana as a client is
//! told them, and the effects lying on it.

use shared::bonus::Effect;
use shared::id::Id;
use shared::vitals::{Vital, VitalNow};

use super::super::Mob;
use crate::ServerWorld;

/// A companion's Health, Mana and effects at a tick.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CompanionState {
    pub(crate) health: VitalNow,
    pub(crate) mana: VitalNow,
    pub(crate) effects: Vec<Effect>,
}

impl Mob {
    /// Its Health, Mana and effects at `tick`.
    pub(crate) fn companion_state(&self, tick: u64) -> CompanionState {
        let limits = self.limits();
        CompanionState {
            health: self.vitals.told(Vital::Health, limits, tick),
            mana: self.vitals.told(Vital::Mana, limits, tick),
            effects: self.spells.effects().to_vec(),
        }
    }
}

impl ServerWorld {
    /// Companion `id`'s state, on whatever level it is.
    pub(crate) fn companion_state(&self, id: Id, tick: u64) -> Option<CompanionState> {
        let mut mobs = self.populations.0.values().flat_map(|p| &p.mobs);
        let mob = mobs.find(|mob| mob.id == id && mob.companion.is_some())?;
        Some(mob.companion_state(tick))
    }
}
