//! Ending the spells laid on a mob: by what an effect undoes, or by Voids.

use shared::id::Id;
use shared::spell::Ends;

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
    let before = one.spells.effects.len();
    (one.spells.effects).retain(|effect| !ends.ends(effect.source));
    let mut ended = one.spells.effects.len() != before;
    if ends == Ends::Spells && one.chilled.is_some() {
        one.chilled = None;
        ended = true;
    }
    one.refresh_spells(tick);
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
    let changed = shared::spell::dispel(&mut one.spells.effects, voids, tick);
    if changed {
        one.refresh_spells(tick);
    }
    changed
}
