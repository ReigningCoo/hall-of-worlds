//! Bandit camps' bounties on the server (Bestiary plan PR 5): each of the
//! camp's own band slain (its bandits, kept with its site, never ambushers)
//! counts for its bounty's step, and once every one is dead the camp is
//! cleared for good: saved with the world, its bounty offered no more, its
//! ambushes and fire stopped. Whoever shared in the last kill has the step
//! done; anyone else's bounty on it fails, as only one clearing counts.

use bevy::prelude::*;
use shared::mob::{camp_band, camp_bandits};
use shared::poi::{ChunkPos, Poi, PoiKind};
use shared::quest::{QuestId, Slot};

use super::progress::{Event, advance};
use super::{cache, done_flags, give_up};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::Kill;
use crate::storage::SiteId;

/// `kill` moves on the bounty of the camp whose band it was of, and clears
/// the camp if it was the band's last.
pub(super) fn band_killed(client: &mut Client, world: &mut ServerWorld, kill: &Kill, now: i64) {
    let SiteId::Poi(chunk) = kill.home else {
        return;
    };
    let Some(camp) = world.pois.in_chunk(chunk) else {
        return;
    };
    if camp.kind != PoiKind::BanditCamp || kill.band != camp_band(camp.seed) {
        return;
    }
    let last = wiped(world, &camp);
    if last {
        clear(world, chunk);
    }
    advance(client, world, Event::BandSlain { camp: chunk, last }, now);
}

/// Whether every one of a camp's own bandits is dead.
pub(super) fn wiped(world: &mut ServerWorld, camp: &Poi) -> bool {
    let bandits = camp_bandits(camp.seed);
    let site = world.site(SiteId::Poi(camp.chunk));
    let dead = site.levels.get(&0).map(|level| &level.dead);
    bandits
        .iter()
        .all(|number| dead.is_some_and(|dead| dead.contains(number)))
}

/// Clears the camp in `chunk` for good, saving it with the world.
pub(super) fn clear(world: &mut ServerWorld, chunk: ChunkPos) {
    if world.quests.cleared_camps.insert(chunk) {
        info!("The bandit camp in {chunk:?} is cleared");
        world.save_world();
        // With whoever's bounty it was.
        world.save_soon = true;
    }
}

/// Whether the camp in `chunk` has been cleared.
pub(crate) fn is_cleared(world: &ServerWorld, chunk: ChunkPos) -> bool {
    world.quests.cleared_camps.contains(&chunk)
}

/// Fails the character's bounties on camps cleared by others: those whose
/// step isn't done. `false` if the client has gone.
pub(super) fn fail_cleared(client: &mut Client, world: &mut ServerWorld, now: i64) -> bool {
    let book = &client.character.quests;
    let on_cleared: Vec<(QuestId, Vec<u32>)> = (book.taken.iter())
        .filter(|(id, _)| matches!(id.slot, Slot::Bounty { camp } if is_cleared(world, camp)))
        .map(|(&id, progress)| (id, progress.counts.clone()))
        .collect();
    let lost: Vec<QuestId> = (on_cleared.into_iter())
        .filter(|(id, counts)| {
            cache::quest(world, *id)
                .is_some_and(|quest| !quest.ready_to_turn_in(&done_flags(&quest, counts)))
        })
        .map(|(id, _)| id)
        .collect();
    let mut sent = true;
    for id in lost {
        sent &= give_up::end(client, world, id, true, now);
    }
    sent
}
