//! Mobs bleeding (combat feedback plan PR 5): a critical cut or stab at
//! enough weapon skill (`combat::Bleed::of`) leaves a wound on the mob, kept
//! with its spells (never saved), joining any it has. Once a second it harms
//! as from whoever gave it (`Harmer::bleeding`), so the kill is theirs, and
//! leaves blood under it (`harm_mob`). Healing stanches it (`heal_mob`).

use shared::combat::Bleed;
use shared::id::Id;

use super::desire::ground_index;
use super::harmed::{Harmer, harm_mob};
use super::spells::find;
use crate::ServerWorld;
use crate::storage::SiteId;

/// `bleed`, if a blow by `by` left one, lies on mob `mob` on `place`. Whether
/// it took (the mob still there).
pub(crate) fn bleed_mob(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    bleed: Option<Bleed>,
    by: Harmer,
) -> bool {
    let Some(bleed) = bleed else {
        return false;
    };
    let Some(one) = find(world, place, mob) else {
        return false;
    };
    let bleed = match one.spells.bleed {
        Some((old, _)) => old.joined(bleed),
        None => bleed,
    };
    one.spells.bleed = Some((bleed, by));
    true
}

/// Every tick: harms the mobs a wound is due to bleed, forgetting wounds
/// that have stopped.
pub(crate) fn bleed_mobs(world: &mut ServerWorld, tick: u64) {
    let mut due = Vec::new();
    for (&place, population) in &mut world.populations.0 {
        for mob in &mut population.mobs {
            let Some((bleed, by)) = &mut mob.spells.bleed else {
                continue;
            };
            if let Some(harm) = bleed.due(tick) {
                due.push((place, mob.id, harm, *by));
            }
            if bleed.stopped(tick) {
                mob.spells.bleed = None;
            }
        }
    }
    for (place, mob, harm, by) in due {
        // On the level it is on now: it may have taken stairs since.
        let on = (place, ground_index(place));
        harm_mob(world, on, mob, harm, by.bleeding(), tick);
    }
}

/// Whether mob `mob` is bleeding, anywhere (for tests).
#[cfg(test)]
pub(crate) fn is_bleeding(world: &ServerWorld, mob: Id) -> bool {
    let mut mobs = world.populations.0.values().flat_map(|p| &p.mobs);
    mobs.find(|one| one.id == mob)
        .is_some_and(|one| one.spells.bleed.is_some())
}
