//! What a companion's Character panel reads of its mob and changes on it
//! (companions' home plan PR 8): its attributes with what it wears, its
//! Health and Mana, its gear wherever the mob is, and its gear changed in
//! its owner's room (`companions::gear_move`).

use shared::companion::SheetVitals;
use shared::id::Id;
use shared::item::Inventory;
use shared::sheet::Attributes;

use super::super::Mob;
use crate::ServerWorld;
use crate::storage::SiteId;

/// What the panel shows of a companion's mob.
pub(crate) struct MobView {
    pub(crate) attributes: Attributes,
    pub(crate) vitals: SheetVitals,
    /// Its gear on its tie: `None` while it keeps none (a pet).
    pub(crate) gear: Option<Inventory>,
}

impl Mob {
    /// What its panel shows of it at `tick`.
    pub(crate) fn panel_view(&self, tick: u64) -> MobView {
        let state = self.companion_state(tick);
        MobView {
            attributes: self.attributes,
            vitals: SheetVitals {
                health: state.health.value.shown(),
                most_health: state.health.most,
                mana: state.mana.value.shown(),
                most_mana: state.mana.most,
            },
            gear: self.companion.as_ref().and_then(|tie| tie.gear.clone()),
        }
    }
}

impl ServerWorld {
    /// Companion `id`'s view, on whatever level it is.
    pub(crate) fn companion_view(&self, id: Id) -> Option<MobView> {
        let tick = self.action_clock.ticks();
        let mob = (self.populations.0.values())
            .flat_map(|population| population.mobs.iter())
            .find(|mob| mob.id == id && mob.companion.is_some())?;
        Some(mob.panel_view(tick))
    }

    /// Changes companion `id`'s gear on `place` by `change`, keeping it
    /// only if `change` says so (`Ok`): worked out again and marked for its
    /// owner's save. `None` if it isn't there or keeps no gear.
    pub(crate) fn change_companion_gear<R, E>(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        change: impl FnOnce(&mut Inventory) -> Result<R, E>,
    ) -> Option<Result<R, E>> {
        let tick = self.action_clock.ticks();
        let mob = self.companion_mob_mut(place, id)?;
        let mut gear = mob.companion.as_ref()?.gear.clone()?;
        let done = change(&mut gear);
        if done.is_ok() {
            super::gear::set_gear(mob, gear, tick);
        }
        Some(done)
    }
}
