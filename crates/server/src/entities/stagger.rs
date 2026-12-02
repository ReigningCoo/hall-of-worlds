//! A mob put back a little by a shield's bash (shields plan PR 7,
//! `combat::BASH_STAGGER`): its next action, and a blow it is winding up,
//! come that much later.

use shared::id::Id;

use crate::ServerWorld;
use crate::combat::ticks_for;
use crate::storage::SiteId;

/// Mob `mob` on `place` loses `energy` at `tick`: whatever it does next
/// comes later, a blow it is winding up too, and its turn is put back to
/// match. Whether it was there.
pub(crate) fn stagger_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    energy: u32,
    tick: u64,
) -> bool {
    let Some(population) = world.populations.0.get_mut(&place) else {
        return false;
    };
    let Some(one) = population.mobs.iter_mut().find(|one| one.id == mob) else {
        return false;
    };
    one.energy.spend(tick, one.speed, energy);
    if let Some(pending) = one.fight.pending.as_mut() {
        pending.lands_at += ticks_for(energy, one.speed);
    }
    // One that was due acts when it now can; one at rest stays at rest.
    let due = one.next_due(tick);
    if population.due.iter().any(|&(_, id)| id == mob) {
        population.due.retain(|&(_, id)| id != mob);
        population.due.insert((due, mob));
    }
    true
}
