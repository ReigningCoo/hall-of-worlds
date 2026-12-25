//! Mobs caught by bolas, nets and lassos (ranged weapons plan PR 7): the
//! effects (`ranged::Tangle`) kept with its spells' (`MobSpells`), so a
//! slowing changes its pace; a hold keeps it still, as a spell's paralysis
//! does, until it is over (`hold.rs`). Not saved: a
//! mob unloaded is free.

use shared::bonus::{Effect, Source};
use shared::creature::Size;
use shared::id::Id;
use shared::ranged::Tangle;
use shared::spot::Spot;

use super::hold::hold_mob;
use super::spells::find;

pub(super) mod own_traps;
pub(crate) mod trapped;
use crate::ServerWorld;
use crate::storage::SiteId;

/// `effects` lie on mob `mob` on `place` from `tick`: whether it is there.
pub(crate) fn entangle_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    effects: Vec<Effect>,
    tick: u64,
) -> bool {
    let Some(one) = find(world, place, mob) else {
        return false;
    };
    let mut held = 0;
    for effect in effects {
        if let Source::Entangled(tangle) = effect.source
            && tangle.holds()
        {
            held += effect.end.unwrap_or(tick).saturating_sub(tick);
        }
        one.spells.lay(effect);
    }
    one.refresh_spells(tick);
    if held > 0 {
        // One owing nothing could act in the very tick the hold ends, before
        // a trap still holding it lays it again (`traps::holds`).
        let last = u64::from(one.energy.ready(tick, one.speed));
        hold_mob(world, place, mob, held + last, tick);
    }
    true
}

/// Takes `tangle` off mob `mob` (let go before it ran out): whether it lay
/// on it. The energy a hold spent stays spent.
pub(crate) fn free_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    tangle: Tangle,
    tick: u64,
) -> bool {
    let Some(one) = find(world, place, mob) else {
        return false;
    };
    let freed = one.spells.take_off(Source::Entangled(tangle));
    one.refresh_spells(tick);
    freed
}

/// Where mob `mob` on `place` stands, its Strength and size, for a hold on
/// it: `None` if it is gone (dead, or the level unloaded).
pub(crate) fn held_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
) -> Option<(Spot, u16, Size)> {
    let one = find(world, place, mob)?;
    let strength = (one.spells.attributes()).map_or(one.attributes.strength, |a| a.strength);
    Some((one.spot, strength, one.size()))
}

/// Whether anything entangling lies on mob `mob` on `place` (tripped,
/// slowed, netted, lassoed, snared, in a pit or constricted), so a blow
/// doesn't ensnare it again.
pub(crate) fn entangled_mob(world: &mut ServerWorld, place: (SiteId, u32), mob: Id) -> bool {
    use Tangle::*;
    find(world, place, mob).is_some_and(|one| {
        [Tripped, Slowed, Netted, Lassoed, Snared, InPit, Constricted]
            .into_iter()
            .any(|tangle| one.spells.is_under(Source::Entangled(tangle)))
    })
}

/// Whether `tangle` lies on mob `mob` on `place` (for tests).
#[cfg(test)]
pub(crate) fn is_tangled(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    tangle: Tangle,
) -> bool {
    find(world, place, mob).is_some_and(|one| one.spells.is_under(Source::Entangled(tangle)))
}
