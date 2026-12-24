//! Quest mobs on coming to a site level, or a site's set into the wilderness (owner): the poi's boss comes back if
//! it is down and the character is on its step or hasn't killed it, and a
//! "Slay" step brings extras of its kind until there are enough for what the
//! character still needs.

use shared::creature::CreatureKind;
use shared::poi::ChunkPos;
use shared::quest::{Hook, Target};

use super::bosses::{boss_quest, regard};
use super::{cache, done_flags};
use crate::ServerWorld;
use crate::connections::Client;

/// The boss and extras for the level the player has just come to.
pub(super) fn quest_mobs(client: &mut Client, world: &mut ServerWorld) {
    let Some(visit) = &client.visit else {
        return;
    };
    // A quest's own dungeon has its creatures from the start, and no boss.
    let Some(place) = visit.quest_place().filter(|at| at.dungeon.is_none()) else {
        return;
    };
    let chunk = place.poi.chunk;
    let boss = (place.deepest.then(|| boss_quest(world, chunk)).flatten())
        .is_some_and(|boss| regard(world, &client.character.quests, boss).brings_back());
    let wanted = kills_wanted(client, world, chunk);
    if !boss && wanted.is_empty() {
        return;
    }
    let Some(ground) = visit.quest_ground(world) else {
        return;
    };
    if boss {
        world.bring_back_boss(&ground);
    }
    for want in wanted {
        let seen = |(x, y)| client.visit.as_mut().is_some_and(|v| v.can_see(x, y));
        world.top_up(&ground, want, seen);
    }
}

/// How many more of each kind the character's open "Slay" and "Collect"
/// steps at the poi in `chunk` still need.
pub(super) fn kills_wanted(
    client: &Client,
    world: &mut ServerWorld,
    chunk: ChunkPos,
) -> Vec<(CreatureKind, u32)> {
    let mut wanted: Vec<(CreatureKind, u32)> = Vec::new();
    for (&id, progress) in &client.character.quests.taken {
        let Some(quest) = cache::quest(world, id) else {
            continue;
        };
        let done = done_flags(&quest, &progress.counts);
        for i in quest.open_steps(&done) {
            let step = &quest.steps[i];
            // Kills to count, or creatures to collect from.
            let (at, kind) = match step.target {
                Target::Poi {
                    chunk,
                    hook: Hook::Kills(kind) | Hook::Collect(kind),
                } => (chunk, kind),
                _ => continue,
            };
            let have = progress.counts.get(i).copied().unwrap_or(0);
            let still = step.count.unwrap_or(1).saturating_sub(have);
            if at != chunk || still == 0 {
                continue;
            }
            match wanted.iter_mut().find(|(k, _)| *k == kind) {
                // Two quests' kills of one kind both count each one slain.
                Some((_, most)) => *most = (*most).max(still),
                None => wanted.push((kind, still)),
            }
        }
    }
    wanted
}
