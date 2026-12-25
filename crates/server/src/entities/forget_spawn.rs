//! Letting go of a mob for good: dead or tamed, its spawn is never made again.

use crate::ServerWorld;
use crate::storage::{MobRecord, SiteId};

/// A mob taken off level `place` for good (died, or tamed: `companion`): its
/// spawn is never made again, and what its site kept of it is let go of and
/// given back (what it carried and wore).
pub(super) fn forget_spawn(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    gone: &super::Mob,
) -> MobRecord {
    // Its home level was waiting for it to come back.
    if !gone.way_back.is_empty()
        && let Some(home) = world.populations.0.get_mut(&(place.0, gone.home_level))
    {
        home.away = home.away.saturating_sub(1);
    }
    // A site's mob about in the wilderness is kept with its site.
    let kept_with = gone.kept_with(place.0);
    if kept_with == SiteId::Wilderness {
        super::wild::touched(world, gone.home);
    }
    // One fewer of its block's about, so the block isn't thought still full.
    if place.0 == SiteId::Wilderness && gone.is_kept() {
        world.wilderness.gone(gone.home);
    }
    let made_with = (kept_with == SiteId::Wilderness)
        .then(|| world.wilderness.areas.take_gear(gone.id))
        .flatten();
    // What it had is saved with the level it belongs on, wherever it has got to.
    // One not kept (developer tools', a quest's extras) is never marked dead.
    let kept = gone.is_kept();
    let site = world.site_mut(kept_with);
    let saved = site.levels.entry(gone.home_level).or_default();
    if kept {
        saved.dead.insert(gone.number);
    }
    saved.mobs.remove(&gone.number);
    saved.unsettled.remove(&gone.number);
    let mut record = saved.records.remove(&gone.id).unwrap_or_default();
    record.gear = record.gear.or(made_with);
    record
}
