//! Someone escorted growing impatient (companions plan PR 14): seconds of
//! play counted from when they were met, while with their quester or waiting
//! by a gate; past their patience (twice the way home,
//! `shared::companion::escort`) their morale falls a step every few minutes.
//! It also falls as any hireling's when knocked out, and gifts raise it. At
//! 0 they set off home alone and the quest fails. Their morale is kept in the
//! quest's progress, as they themselves are never saved.

use shared::companion::escort::{impatience_fall, patience};
use shared::companion::{HIRED_MORALE, Morale};
use shared::poi::CHUNK_SIZE;
use shared::quest::QuestId;

use super::escortee::{escort_step, escortee_id, who};
use super::{cache, unix_now};
use crate::ServerWorld;
use crate::companions::{escort_morale, escort_morale_fall, part_escort, went_home};
use crate::connections::Client;
use crate::storage::EscortAt;

/// Action ticks a second.
const TICKS_A_SECOND: u64 = 20;

/// Counts the seconds gone by for every escort met, lowering morale past
/// their patience, and fails those whose morale has gone. `false` if the
/// client has gone.
pub(super) fn count_time(client: &mut Client, world: &mut ServerWorld) -> bool {
    let met: Vec<QuestId> = (client.character.quests.taken.iter())
        .filter(|(_, p)| matches!(p.escort, Some(EscortAt::With | EscortAt::AtGate { .. })))
        .map(|(id, _)| *id)
        .collect();
    let tick = world.action_clock.ticks();
    let seen = &mut client.quest_seen.escort;
    if met.is_empty() {
        seen.clock = None;
        return true;
    }
    let since = *seen.clock.get_or_insert(tick);
    let seconds = tick.saturating_sub(since) / TICKS_A_SECOND;
    seen.clock = Some(since + seconds * TICKS_A_SECOND);
    met.into_iter().all(|id| one(client, world, id, seconds))
}

/// One escort's time moved on `seconds`, its morale kept and lowered.
fn one(client: &mut Client, world: &mut ServerWorld, id: QuestId, seconds: u64) -> bool {
    let mob = escortee_id(client, id);
    let Some(quest) = cache::quest(world, id) else {
        return true;
    };
    let patient = escort_step(&quest).map_or(0, |(_, from)| patience(points(world, from, id.town)));
    let Some(progress) = client.character.quests.taken.get_mut(&id) else {
        return true;
    };
    let before = progress.escort_seconds;
    progress.escort_seconds = before.saturating_add(seconds);
    let fall = impatience_fall(before, progress.escort_seconds, patient);
    if seconds > 0 {
        client.unsaved = true;
    }
    let with = progress.escort == Some(EscortAt::With);
    let saved = Morale::new(progress.escort_morale.unwrap_or(HIRED_MORALE));
    if fall > 0 && with && !escort_morale_fall(client, world, mob, fall) {
        return false;
    }
    // With them, the companion's morale is the one that moves (fights,
    // gifts); waiting by a gate, the quest's.
    let mut morale = match with {
        true => escort_morale(client, mob).unwrap_or(saved),
        false => saved,
    };
    if !with {
        morale.fall(fall);
    }
    let progress = client
        .character
        .quests
        .taken
        .get_mut(&id)
        .expect("found above");
    if progress.escort_morale != Some(morale.value()) {
        progress.escort_morale = Some(morale.value());
        client.unsaved = true;
    }
    if !morale.is_gone() {
        return true;
    }
    // Had enough: home alone, and the quest fails (Claude's choice).
    let name = who(&quest).map_or_else(String::new, |who| who.name);
    bevy::log::info!(
        "{}'s escort in quest {id:?} went home alone",
        client.in_log()
    );
    part_escort(client, world, mob, false)
        && went_home(client, mob, name)
        && super::give_up::end(client, world, id, true, unix_now())
}

/// World map points between two chunks' middles, east-west the nearer way
/// round the planet.
fn points(world: &ServerWorld, from: shared::poi::ChunkPos, to: shared::poi::ChunkPos) -> u64 {
    let dx = ((from.x - to.x) * CHUNK_SIZE).rem_euclid(world.width);
    let dx = dx.min(world.width - dx);
    let dy = (from.y - to.y) * CHUNK_SIZE;
    dx.unsigned_abs().max(dy.unsigned_abs())
}
