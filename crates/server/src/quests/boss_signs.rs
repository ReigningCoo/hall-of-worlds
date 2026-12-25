//! The sign over a quest boss the player can see (owner): a red "!" for a
//! quest they don't have and haven't dealt with, the quest's colour while on
//! its step, none once dealt with. Sent as `QuestNews::Bosses` when it changes.

use shared::id::Id;
use shared::poi::ChunkPos;
use shared::protocol::{BossMark, QuestNews, ServerMessage};

use super::bosses::{boss_quest, regard};
use crate::ServerWorld;
use crate::connections::Client;
use crate::entities::Mob;

/// Sends the signs over the bosses in sight, if they have changed. `false` if
/// the client has gone.
pub(super) fn tell_bosses(client: &mut Client, world: &mut ServerWorld) -> bool {
    let marks = bosses_seen(client, world);
    if marks == client.quest_seen.bosses {
        return true;
    }
    client.quest_seen.bosses = marks.clone();
    client
        .link
        .send(&ServerMessage::Quest(QuestNews::Bosses(marks)))
}

/// The boss on the player's level, if they can see it, and its sign for them.
fn bosses_seen(client: &Client, world: &mut ServerWorld) -> Vec<BossMark> {
    let Some((id, chunk)) = boss_in_sight(client, world) else {
        return Vec::new();
    };
    let Some(boss) = boss_quest(world, chunk) else {
        return Vec::new();
    };
    let sign = regard(world, &client.character.quests, boss).sign(boss.kind);
    sign.map(|sign| BossMark { id, sign }).into_iter().collect()
}

/// A quest boss on the player's level they have been told of, with its site's
/// poi: only one of the poi in `chunk`, if given.
fn boss_seen<'a>(
    client: &Client,
    world: &'a ServerWorld,
    chunk: Option<ChunkPos>,
) -> Option<(&'a Mob, ChunkPos)> {
    let visit = client.visit.as_ref()?;
    let place = visit.population();
    let mobs = world.populations.0.get(&place)?.mobs.iter();
    mobs.filter(|mob| mob.is_quest_boss() && client.seen_entities.contains_key(&mob.id))
        .filter_map(|mob| {
            let at = visit.poi().map(|poi| poi.chunk);
            Some((mob, at.or_else(|| mob.home_chunk(place.0))?))
        })
        .find(|&(_, at)| chunk.is_none_or(|chunk| chunk == at))
}

/// Which quest boss the player sees, with its site's poi.
pub(super) fn boss_in_sight(client: &Client, world: &ServerWorld) -> Option<(Id, ChunkPos)> {
    let (boss, chunk) = boss_seen(client, world, None)?;
    Some((boss.id, chunk))
}

/// The cell of the quest boss the player sees (of the poi in `chunk`, if
/// given): its dot.
pub(super) fn boss_cell(
    client: &Client,
    world: &ServerWorld,
    chunk: Option<ChunkPos>,
) -> Option<(i64, i64)> {
    Some(boss_seen(client, world, chunk)?.0.position)
}
