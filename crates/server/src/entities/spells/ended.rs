//! Ending the spells laid on a mob: by what an effect undoes, or by Voids.
//! Let go of by a paralysis, it can act as soon as it could without it.

use shared::bonus::paralysed_for;
use shared::id::Id;
use shared::spell::Ends;

use super::super::Mob;
use super::find;
use crate::ServerWorld;
use crate::storage::SiteId;

/// Ends the spells' effects `ends` ends on mob `mob` (dispelling ends a
/// chill too). Whether any were.
pub(crate) fn end_mob_spells(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    ends: Ends,
    tick: u64,
) -> bool {
    let Some(one) = find(world, place, mob) else {
        return false;
    };
    let held = paralysed_for(&one.spells.effects, tick);
    let before = one.spells.effects.len();
    (one.spells.effects).retain(|effect| !ends.ends(effect.source));
    let mut ended = one.spells.effects.len() != before;
    if ends == Ends::Spells && one.chilled.is_some() {
        one.chilled = None;
        ended = true;
    }
    let sooner = one.let_go(held, tick);
    one.refresh_spells(tick);
    if sooner {
        turn_again(world, place, mob, tick);
    }
    ended
}

/// `voids` Voids dispel mob `mob`'s spells (`spell::dispel`; a chill is
/// kept apart, so it stays). Whether any was.
pub(crate) fn dispel_mob_spells(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    voids: u32,
    tick: u64,
) -> bool {
    let Some(one) = find(world, place, mob) else {
        return false;
    };
    let held = paralysed_for(&one.spells.effects, tick);
    if !shared::spell::dispel(&mut one.spells.effects, voids, tick) {
        return false;
    }
    let sooner = one.let_go(held, tick);
    one.refresh_spells(tick);
    if sooner {
        turn_again(world, place, mob, tick);
    }
    true
}

impl Mob {
    /// Its paralysis had `before` ticks to go before some spells were ended at
    /// `tick`: the energy spent on what is no longer to come is given back,
    /// whatever its speed was when it was spent, and a blow it put off comes
    /// that much sooner. Whether any was.
    fn let_go(&mut self, before: u64, tick: u64) -> bool {
        let after = paralysed_for(&self.spells.effects, tick);
        let sooner = before.saturating_sub(after);
        let cost = (self.spells.held).let_go(tick, self.speed, (before, sooner));
        self.energy.give_back(tick, self.speed, cost);
        self.fight.bring_on(sooner);
        sooner > 0
    }
}

/// Moves mob `mob`'s turn to when it can now act.
fn turn_again(world: &mut ServerWorld, place: (SiteId, u32), mob: Id, tick: u64) {
    if let Some(population) = world.populations.0.get_mut(&place) {
        population.turn_again(mob, tick);
    }
}

#[cfg(test)]
mod tests;
