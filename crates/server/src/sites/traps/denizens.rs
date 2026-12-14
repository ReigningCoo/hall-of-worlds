//! Denizens and their own traps (traps plan PR 9): each tick, before mobs
//! move, the cells each site level's denizens keep off (`DenizenTraps`, by
//! `SetTrap::denizen_avoids`: their routes go round them as round a wall),
//! and, as one comes into a trap's cell, its safety worked
//! (`work_as_denizen`): a lever or hole making it safe for its time for
//! whoever follows, a key turned and turned back leaving it as it was.

use std::collections::{BTreeMap, BTreeSet};

use shared::id::Id;
use shared::trap::{DenizenWay, SafeFor, SetTrap};

use super::{TrapNow, TrapPlace, is_ready, trap_mut, traps_on};
use crate::ServerWorld;
use crate::storage::SiteId;

/// One site level's traps as its denizens see them.
#[derive(Clone, Debug, Default)]
pub(crate) struct DenizenTraps {
    /// Its traps, each with whether it can go off now.
    traps: Vec<(SetTrap, bool)>,
    /// The locks each mob carries a key to (`MobRecord::carried`).
    keys: BTreeMap<Id, BTreeSet<Id>>,
}

impl DenizenTraps {
    /// The cells denizen `mob`, weighing `grams` (`levitating` or not),
    /// keeps off.
    pub(crate) fn avoided(&self, mob: Id, grams: u32, levitating: bool) -> BTreeSet<(i64, i64)> {
        let keys = self.keys.get(&mob);
        let carries = |lock| keys.is_some_and(|keys| keys.contains(&lock));
        (self.traps.iter())
            .filter(|(trap, ready)| trap.denizen_avoids((grams, levitating), *ready, carries))
            .map(|(trap, _)| {
                let (x, y) = trap.at.cell();
                (i64::from(x), i64::from(y))
            })
            .collect()
    }
}

/// Every site level with mobs and traps, as its denizens see its traps now.
pub(crate) fn denizen_traps(world: &mut ServerWorld) -> BTreeMap<(SiteId, u32), DenizenTraps> {
    let now = TrapNow::of(world);
    let places: Vec<(SiteId, u32)> = (world.populations.0.keys())
        .filter(|(site, _)| *site != SiteId::Wilderness)
        .copied()
        .collect();
    let mut all = BTreeMap::new();
    for (site, index) in places {
        let traps = traps_on(world, TrapPlace { site, index }).to_vec();
        if traps.is_empty() {
            continue;
        }
        let traps = (traps.into_iter())
            .map(|trap| {
                let ready = is_ready(world, &trap, now);
                (trap, ready)
            })
            .collect();
        let saved = world.site(site).levels.get(&index);
        let keys = (saved.iter().flat_map(|level| &level.records))
            .map(|(&mob, record)| {
                let locks = (record.carried.iter())
                    .filter_map(shared::smithing::key_lock)
                    .collect();
                (mob, locks)
            })
            .collect();
        all.insert((site, index), DenizenTraps { traps, keys });
    }
    all
}

/// Denizen `mob` has come into `trap`'s cell on `place`: whether it passes
/// it safely, working its safety if it has to. A timed safety (a lever, a
/// hole) is left worked; a lock is turned back behind it.
pub(super) fn work_as_denizen(
    world: &mut ServerWorld,
    (place, mob): (TrapPlace, Id),
    trap: &SetTrap,
    now: TrapNow,
) -> bool {
    let keys = denizen_keys(world, place, mob);
    match trap.denizen_way(|lock| keys.contains(&lock)) {
        DenizenWay::Passes => true,
        DenizenWay::Works(work) => {
            let Some(safety) = trap.safety else {
                return true;
            };
            if matches!(safety.safe_for, SafeFor::Seconds(_))
                && let Ok(safe) = safety.work(work, trap.safe, now.ms)
                && let Some(kept) = trap_mut(world, place, trap.id)
            {
                kept.safe = safe;
            }
            true
        }
        DenizenWay::Avoids | DenizenWay::Stranger => false,
    }
}

/// The locks `mob` on `place` carries keys to.
fn denizen_keys(world: &mut ServerWorld, place: TrapPlace, mob: Id) -> BTreeSet<Id> {
    let saved = world.site(place.site).levels.get(&place.index);
    let record = saved.and_then(|level| level.records.get(&mob));
    (record.iter().flat_map(|record| &record.carried))
        .filter_map(shared::smithing::key_lock)
        .collect()
}
