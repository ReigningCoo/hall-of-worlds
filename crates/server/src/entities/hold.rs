//! A mob held still a while: paralysed (`spells.rs`), entangled or caught in
//! a trap (`entangle.rs`), or by an eye's gaze (`gaze.rs`). It spends the
//! energy it would have gained meanwhile at once, a blow it is winding up
//! lands that much later, and its turn is put back to match.

use shared::energy::ticks_cost;
use shared::id::Id;

use crate::ServerWorld;
use crate::storage::SiteId;

/// Mob `mob` on `place` does nothing for `ticks` from `tick`. Whether it is
/// there.
pub(super) fn hold_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    ticks: u64,
    tick: u64,
) -> bool {
    let Some(population) = world.populations.0.get_mut(&place) else {
        return false;
    };
    let Some(one) = population.mobs.iter_mut().find(|one| one.id == mob) else {
        return false;
    };
    one.energy
        .spend(tick, one.speed, ticks_cost(ticks, one.speed));
    one.fight.put_off(ticks);
    population.turn_again(mob, tick);
    true
}

#[cfg(test)]
mod tests;
