//! A companion's own gear (companions plan PR 13), kept on its `Tie` and
//! saved with its owner (`companions`): what a hireling would take from its
//! owner in a trade (the looting rules, `desire::worth_to_companion`), taking
//! it into its gear and changing into it (`Mob::regear`, waiting the time
//! changing takes), and what is taken back out of it while it lies knocked
//! out. Each change re-derives its kit, so its default script follows its
//! gear, and is marked for its owner's save (`take_gear_change`).

use shared::behaviour::Desire;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, StackLimits};

use super::super::Mob;
use super::super::desire::{Have, into_gear, worth_to_companion};
use crate::ServerWorld;
use crate::combat::ticks_for;
use crate::ids::new_id;
use crate::storage::SiteId;

/// The kinds of everything `gear` holds, worn or carried, for its kit.
pub(crate) fn gear_kinds(gear: &Inventory) -> Vec<ItemKind> {
    gear.clone()
        .spilled()
        .iter()
        .map(|item| item.kind)
        .collect()
}

impl ServerWorld {
    /// Companion `id` on level `place`, if there.
    fn companion_mob_mut(&mut self, place: (SiteId, u32), id: Id) -> Option<&mut Mob> {
        let population = self.populations.0.get_mut(&place)?;
        let mob = population.mobs.iter_mut().find(|mob| mob.id == id)?;
        mob.companion.is_some().then_some(mob)
    }

    /// Companion `id`'s gear, if it changed since last taken: for its
    /// owner's save.
    pub(crate) fn take_gear_change(&mut self, place: (SiteId, u32), id: Id) -> Option<Inventory> {
        let tie = self.companion_mob_mut(place, id)?.companion.as_mut()?;
        if !std::mem::take(&mut tie.gear_changed) {
            return None;
        }
        tie.gear.clone()
    }

    /// Companion `id`'s gear and where it stands, while it lies knocked out
    /// on `place`: what its owner may take back.
    pub(crate) fn knocked_out_gear(
        &self,
        place: (SiteId, u32),
        id: Id,
    ) -> Option<(Vec<Item>, shared::spot::Spot)> {
        let population = self.populations.0.get(&place)?;
        let mob = population.mobs.iter().find(|mob| mob.id == id)?;
        let tie = mob.companion.as_ref().filter(|tie| tie.out)?;
        Some((tie.gear.clone()?.spilled(), mob.spot))
    }

    /// Whether hireling `id` on `place` would take `item` from its owner:
    /// better than what it has, by the looting rules.
    pub(crate) fn hireling_wants(&self, place: (SiteId, u32), id: Id, item: &Item) -> bool {
        self.companion_desire(place, id, item).is_some()
    }

    /// What companion `id` on `place` would want `item` for, standing and
    /// keeping its own gear: none if it doesn't.
    fn companion_desire(&self, place: (SiteId, u32), id: Id, item: &Item) -> Option<Desire> {
        let population = self.populations.0.get(&place)?;
        let mob = population.mobs.iter().find(|mob| mob.id == id)?;
        let tie = mob.companion.as_ref()?;
        if tie.out || tie.gear.is_none() {
            return None;
        }
        worth_to_companion(&Have::of(mob, &self.populations.5), item)
    }

    /// Hireling `id` on `place` takes `item` into its gear and changes into
    /// it: what it took off, or `item` back if it doesn't want it now.
    #[allow(clippy::result_large_err)] // Handing it back whole is the point.
    pub(crate) fn give_companion(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        item: Item,
    ) -> Result<Vec<Item>, Item> {
        let tick = self.action_clock.ticks();
        let Some(desire) = self.companion_desire(place, id, &item) else {
            return Err(item);
        };
        let Some(mob) = self.companion_mob_mut(place, id) else {
            return Err(item);
        };
        let Some(mut gear) = mob.companion.as_ref().and_then(|tie| tie.gear.clone()) else {
            return Err(item);
        };
        let changing = [&item];
        let mut cost = gear.changing_cost(&changing);
        let off = into_gear(&mut gear, desire, item)?;
        cost += gear.changing_cost(&off.iter().collect::<Vec<_>>());
        let ticks = ticks_for(cost, mob.speed);
        set_gear(mob, gear, tick);
        self.wait_mob(place, id, tick + ticks);
        Ok(off)
    }

    /// Takes `item` (whole) out of companion `id`'s gear on `place`.
    pub(crate) fn take_from_companion(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        item: Id,
    ) -> Option<Item> {
        let tick = self.action_clock.ticks();
        let mob = self.companion_mob_mut(place, id)?;
        let mut gear = mob.companion.as_ref()?.gear.clone()?;
        let taken = gear.hand_over(item)?;
        set_gear(mob, gear, tick);
        Some(taken)
    }

    /// Puts `item` back with what companion `id` on `place` carries (what
    /// was left of something partly taken back): `item` back if there is
    /// no room, or it isn't there.
    #[allow(clippy::result_large_err)] // Handing it back whole is the point.
    pub(crate) fn put_back_on_companion(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        item: Item,
    ) -> Result<(), Item> {
        let mut back = Some(item);
        let given = self.edit_companion_gear(place, id, |gear| {
            let item = back.take().expect("taken once");
            gear.give(item, StackLimits::default(), &mut new_id)
        });
        match given {
            Some(given) => given,
            None => Err(back.take().expect("not taken")),
        }
    }

    /// Companion `id`'s gear on `place` to change without working its gear
    /// out again (what the mob already counts, as a shot's ammunition),
    /// marked for its owner's save: `None` if it isn't there or keeps none.
    pub(in crate::entities) fn companion_gear_mut(
        &mut self,
        place: (SiteId, u32),
        id: Id,
    ) -> Option<&mut Inventory> {
        let tie = self.companion_mob_mut(place, id)?.companion.as_mut()?;
        tie.gear_changed = true;
        tie.gear.as_mut()
    }

    /// Changes companion `id`'s gear on `place` by `change`, then works it
    /// out again (`set_gear`): what `change` gave, or `None` if it isn't
    /// there or keeps no gear.
    pub(in crate::entities) fn edit_companion_gear<R>(
        &mut self,
        place: (SiteId, u32),
        id: Id,
        change: impl FnOnce(&mut Inventory) -> R,
    ) -> Option<R> {
        let tick = self.action_clock.ticks();
        let mob = self.companion_mob_mut(place, id)?;
        let mut gear = mob.companion.as_ref()?.gear.clone()?;
        let done = change(&mut gear);
        set_gear(mob, gear, tick);
        Some(done)
    }

    /// Mob `id` on `place` does nothing more until `tick` (changing).
    fn wait_mob(&mut self, place: (SiteId, u32), id: Id, tick: u64) {
        let Some(population) = self.populations.0.get_mut(&place) else {
            return;
        };
        population.due.retain(|&(_, due)| due != id);
        population.due.insert((tick, id));
    }
}

/// `mob` now has `gear`: worked out again from it, its kit from what it
/// holds, marked for its owner's save.
fn set_gear(mob: &mut Mob, gear: Inventory, tick: u64) {
    mob.regear(&gear, tick);
    if let Some(tie) = mob.companion.as_mut() {
        tie.kit = tie.kit.with_gear(gear_kinds(&gear));
        tie.gear = Some(gear);
        tie.gear_changed = true;
    }
}
