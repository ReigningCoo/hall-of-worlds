//! A coated weapon's poison getting into a mob (ranged weapons plan PR 8):
//! the wound's draining and weakening (`coating::wound`) laid on it as a
//! spell's would be (`lay_on_mob`), the draining harming as from whoever
//! struck, so a mob can die of it. Only once a blow or shot cut or stabbed it
//! (`coating::enters`): a blunt hit, or one armour stopped, wipes the coating
//! off for nothing.

use shared::coating::{Coating, wound};
use shared::id::Id;

use super::Harmer;
use super::spells::lay_on_mob;
use crate::ServerWorld;
use crate::storage::SiteId;

/// `coating` gets into mob `mob` on `place` (its harmer's level `index`) at
/// `tick`: whether anything took.
pub(crate) fn wound_mob(
    world: &mut ServerWorld,
    (place, index): ((SiteId, u32), u32),
    mob: Id,
    coating: &Coating,
    by: Harmer,
    tick: u64,
) -> bool {
    let mut took = false;
    for effect in wound(coating, tick) {
        took |= lay_on_mob(world, place, mob, effect, (by, index), tick);
    }
    took
}

/// Whether a coated weapon's poison lies on mob `mob`, anywhere (for tests).
#[cfg(test)]
pub(crate) fn is_wounded(world: &ServerWorld, mob: Id) -> bool {
    use shared::bonus::Source;
    use shared::coating::Wound;
    let mut mobs = world.populations.0.values().flat_map(|p| &p.mobs);
    mobs.find(|one| one.id == mob).is_some_and(|one| {
        [Wound::Draining, Wound::Weakening]
            .into_iter()
            .any(|wound| one.spells.is_under(Source::Coated(wound)))
    })
}
