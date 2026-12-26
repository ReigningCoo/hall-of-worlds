//! Whom a constrictor holds in its coils (`shared::creature::coiled`), for players to
//! see it wound round them (`EntityLook::gripping`). Only for looks: the hold itself is
//! an effect on whoever is held (`entangle.rs`, `connections/combat/coils.rs`). Not saved.

use shared::id::Id;

use super::Mob;
use crate::ServerWorld;
use crate::storage::SiteId;

impl Mob {
    /// Whether it holds the one it fights in its coils at `tick`.
    pub(super) fn gripping(&self, tick: u64) -> bool {
        (self.fight.gripping).is_some_and(|(who, until)| tick < until && self.target == Some(who))
    }
}

/// Mob `mob` on `place` holds `who` in its coils `until` this tick.
pub(crate) fn mob_grips(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    (who, until): (Id, u64),
) {
    let population = world.populations.0.get_mut(&place);
    let mob = population.and_then(|p| p.mobs.iter_mut().find(|one| one.id == mob));
    if let Some(mob) = mob {
        mob.fight.gripping = Some((who, until));
    }
}
