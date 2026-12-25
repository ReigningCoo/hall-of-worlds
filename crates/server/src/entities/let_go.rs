//! Letting go of levels nobody has been on for a while (`sync`), and of mobs
//! no save keeps (a quest's extras, split-off halves, developer tools'): what
//! one of those had picked up, been given or had stuck in it is left on the
//! ground, as nothing else would remember it.

use std::collections::BTreeSet;
use std::time::Instant;

use super::desire::ground_index;
use super::{KEPT_FOR, Mob};
use crate::ServerWorld;
use crate::storage::SiteId;

/// Lets go of the levels nobody is on (`in_use`) once they have settled and
/// stood empty for `KEPT_FOR`.
pub(super) fn let_go_of_levels(world: &mut ServerWorld, in_use: &BTreeSet<(SiteId, u32)>) {
    let now = Instant::now();
    let mut gone = Vec::new();
    world.populations.0.retain(|&level, population| {
        // The wilderness's live areas keep their own (`wild`).
        if level.0 == SiteId::Wilderness {
            return true;
        }
        if in_use.contains(&level) || !population.is_settled() {
            population.empty_since = None;
            return true;
        }
        let keep = now.duration_since(*population.empty_since.get_or_insert(now)) < KEPT_FOR;
        if !keep {
            gone.push((level, std::mem::take(&mut population.mobs)));
        }
        keep
    });
    for (level, mobs) in gone {
        mobs.iter().for_each(|mob| leave_carried(world, level, mob));
    }
}

/// `mob`, let go of from `place`, leaves what it carried where it stood if no
/// save keeps it (companions, those escorted and the inn's folk are others'
/// to keep).
pub(super) fn leave_carried(world: &mut ServerWorld, place: (SiteId, u32), mob: &Mob) {
    let others = mob.companion.is_some() || mob.escort.is_some() || mob.peaceful();
    if mob.is_kept() || others {
        return;
    }
    let site = mob.kept_with(place.0);
    let had = (world.site(site).levels.get(&mob.home_level))
        .is_some_and(|level| level.records.contains_key(&mob.id));
    if !had {
        return;
    }
    let level = world.site_mut(site).levels.entry(mob.home_level);
    let record = level.or_default().records.remove(&mob.id);
    let carried = record.map(|record| record.carried).unwrap_or_default();
    if carried.is_empty() {
        return;
    }
    let at = world.on_ground(place.0, mob.spot);
    let level = (world.site_mut(place.0).levels).entry(ground_index(place));
    crate::ground::drop_at(&mut level.or_default().ground, mob.size(), at, carried);
}

#[cfg(test)]
mod tests;
