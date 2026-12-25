//! What one's own hireling is given and asked for through the trade window
//! (companions plan PR 13, companions' home plan PR 3). It carries anything
//! there is room for (`hireling_will_carry`): what is better for it by the
//! looting rules (`desire::worth_to_companion`) it changes into, waiting the
//! time changing takes, and what it then wears is locked, so it never swaps
//! it out by itself; the rest goes into its pack. Anything it holds, carried
//! or worn, can be asked for (`companion_held`, `take_from_hireling`), coming
//! back unlocked. A pet (PR 9, `shared::tack`) puts on tack it can wear in
//! place of its old piece, which comes back whole; the rest goes into its
//! tack's pack.

use shared::behaviour::Desire;
use shared::companion::CompanionKind;
use shared::id::Id;
use shared::item::{Inventory, Item, StackLimits};
use shared::trade::Share;

use super::super::desire::{Have, into_gear, worth_to_companion};
use super::gear::set_gear;
use crate::ServerWorld;
use crate::combat::ticks_for;
use crate::ids::new_id;
use crate::storage::SiteId;

impl ServerWorld {
    /// What companion `id` on `place` holds, carried and worn, while it is
    /// up: what its owner may ask for.
    pub(crate) fn companion_held(&self, place: (SiteId, u32), id: Id) -> Option<Inventory> {
        let population = self.populations.0.get(&place)?;
        let mob = population.mobs.iter().find(|mob| mob.id == id)?;
        let tie = mob.companion.as_ref().filter(|tie| !tie.out)?;
        tie.gear.clone()
    }

    /// Whether hireling `id` on `place` would take `item` from its owner:
    /// anything it would change into, or that there is room for in its pack.
    pub(crate) fn hireling_will_carry(&self, place: (SiteId, u32), id: Id, item: &Item) -> bool {
        if self.companion_desire(place, id, item).is_some() || self.pet_wears(place, id, item) {
            return true;
        }
        let Some(mut gear) = self.companion_held(place, id) else {
            return false;
        };
        (gear.give(item.clone(), StackLimits::default(), &mut new_id)).is_ok()
    }

    /// Which of `gifts` hireling `id` on `place` would still hold were it
    /// given them all, one after another: not those there is no room for by
    /// then, nor those it would change out of again.
    pub(crate) fn would_keep(&self, place: (SiteId, u32), id: Id, gifts: Vec<Item>) -> Vec<Item> {
        let Some(mut gear) = self.companion_held(place, id) else {
            return Vec::new();
        };
        let mut kept: Vec<Item> = Vec::new();
        for gift in gifts {
            let item = gift.clone();
            let given = match self.companion_desire(place, id, &item) {
                Some(desire) => into_gear(&mut gear, desire, item),
                None => Err(item),
            };
            // What it takes off for it: nothing, when it goes into the pack.
            let taken_off = match given {
                Ok(off) => Some(off),
                Err(item) => (gear.give(item, StackLimits::default(), &mut new_id))
                    .is_ok()
                    .then(Vec::new),
            };
            if let Some(off) = taken_off {
                kept.retain(|had| !off.iter().any(|item| item.id == had.id));
                kept.push(gift);
            }
        }
        kept
    }

    /// Whether companion `id` on `place` is a pet that would put `item` on:
    /// tack it can wear.
    fn pet_wears(&self, place: (SiteId, u32), id: Id, item: &Item) -> bool {
        let Some(mut gear) = self.companion_held(place, id) else {
            return false;
        };
        let pet = self.populations.0.get(&place).and_then(|population| {
            let mob = population.mobs.iter().find(|mob| mob.id == id)?;
            mob.companion
                .as_ref()
                .map(|tie| tie.kind == CompanionKind::Pet)
        });
        pet == Some(true) && item.tack().is_some() && gear.put_on_tack(item.clone()).is_ok()
    }

    /// What companion `id` on `place` would want `item` for, standing and
    /// keeping its own gear: none if it doesn't.
    pub(super) fn companion_desire(
        &self,
        place: (SiteId, u32),
        id: Id,
        item: &Item,
    ) -> Option<Desire> {
        let population = self.populations.0.get(&place)?;
        let mob = population.mobs.iter().find(|mob| mob.id == id)?;
        let tie = mob.companion.as_ref()?;
        if tie.out || tie.gear.is_none() {
            return None;
        }
        worth_to_companion(&Have::of(mob, &self.populations.5), item)
    }

    /// Hireling `id` on `place` takes `item` into its gear, changing into it
    /// if it is better (and locking it on, if worn), else into its pack:
    /// what it took off, or `item` back if there is no room for it.
    #[allow(clippy::result_large_err)] // Handing it back whole is the point.
    pub(crate) fn give_companion(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        item: Item,
    ) -> Result<Vec<Item>, Item> {
        let tick = self.action_clock.ticks();
        if self.pet_wears(place, id, &item) {
            return self.tack_on_pet(place, id, item);
        }
        let desire = self.companion_desire(place, id, &item);
        let Some(mob) = self.companion_mob_mut(place, id) else {
            return Err(item);
        };
        let Some(mut gear) = mob.companion.as_ref().and_then(|tie| tie.gear.clone()) else {
            return Err(item);
        };
        let given = item.id;
        let mut cost = 0;
        let mut off = Vec::new();
        let left = match desire {
            Some(desire) => {
                let putting_on = gear.changing_cost(&[&item]);
                match into_gear(&mut gear, desire, item) {
                    Ok(came_off) => {
                        cost =
                            putting_on + gear.changing_cost(&came_off.iter().collect::<Vec<_>>());
                        off = came_off;
                        None
                    }
                    Err(item) => Some(item),
                }
            }
            None => Some(item),
        };
        if let Some(item) = left {
            gear.give(item, StackLimits::default(), &mut new_id)?;
        }
        if gear.worn.iter().any(|worn| worn.id == given) {
            gear.set_locked(given, true);
        }
        let ticks = ticks_for(cost, mob.speed);
        set_gear(mob, gear, tick);
        if cost > 0 {
            self.wait_mob(place, id, tick + ticks);
        }
        Ok(off)
    }

    /// Pet `id` on `place` puts on `item`, tack it can wear: its old piece
    /// back, whole.
    #[allow(clippy::result_large_err)] // Handing it back whole is the point.
    fn tack_on_pet(&mut self, place: (SiteId, u32), id: Id, item: Item) -> Result<Vec<Item>, Item> {
        let tick = self.action_clock.ticks();
        let back = item.clone();
        let Some(mob) = self.companion_mob_mut(place, id) else {
            return Err(item);
        };
        let Some(mut gear) = mob.companion.as_ref().and_then(|tie| tie.gear.clone()) else {
            return Err(item);
        };
        let old = gear.put_on_tack(item).map_err(|_| back)?;
        set_gear(mob, gear, tick);
        Ok(old.into_iter().collect())
    }

    /// `share` of what hireling `id` on `place` holds taken out of its gear
    /// for its owner, unlocked: `None` if it no longer holds that much.
    pub(crate) fn take_from_hireling(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        share: Share,
    ) -> Option<Item> {
        let taken = self.edit_companion_gear(place, id, |gear| {
            let mut taken = gear.take_share(share, &mut new_id)?;
            taken.set_locked(false);
            Some(taken)
        });
        taken.flatten()
    }
}
