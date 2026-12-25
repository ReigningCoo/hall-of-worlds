//! Escorts (owner): someone to see home, found on the deepest level of their
//! step's poi, seen there by everyone. Come near, they join their quester as
//! a quest hireling (companions plan PR 14: `escort_with.rs`), if a hireling
//! slot is free, following from level to level and site to site and onto
//! the world map, where the two go at the slower's pace (`world_gait`). They
//! won't leave their planet: through a World Gate they stay behind, waiting
//! by it (`EscortAt::AtGate`). Brought into the giver's town, they are home:
//! the step is done and they go. Killed while waiting, the quest fails
//! (`escortee_killed`); grown too impatient (`escort_mood.rs`), they set off
//! home alone and it fails too.

use std::collections::BTreeSet;

use shared::protocol::{QuestNews, ServerMessage};
use shared::quest::{Quest, QuestId};
use shared::spot::Spot;

use super::escortee::{escort_step, escortee_id, made, who};
use super::{cache, done_flags};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::{EscortAt, SiteId};

/// How near a quester must come to someone waiting, in cells (or world map
/// points by a gate), for them to join (Claude).
pub(super) const MEET_GAP: i64 = 2;

/// How near a player in the wilderness is to someone waiting there, in cells,
/// when they are about: a block, so always in the player's area.
const IN_AREA: i64 = 64;

/// What `keep_escorts` remembers for a client between ticks.
#[derive(Clone, Debug, Default)]
pub(crate) struct EscortSeen {
    /// The tick their escorts' time was last counted to (`escort_mood.rs`).
    pub(super) clock: Option<u64>,
    /// Escorts met with no room to join, already told so while near.
    pub(super) refused: BTreeSet<QuestId>,
}

/// A player's quests with an escortee under way, as their client is told.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Escorting {
    /// Those with them.
    with: Vec<QuestId>,
    /// Those waiting by a World Gate, and the world map point they wait at.
    at_gates: Vec<(QuestId, (i64, i64))>,
}

/// Every tick, for one player in a group of `size` at most: their escorts
/// met (looked for only when they have `arrived` on another level), joining,
/// following, staying behind and seen home, their time and morale. `false`
/// if the client has gone.
pub(super) fn keep_escorts(
    client: &mut Client,
    world: &mut ServerWorld,
    arrived: bool,
    size: u8,
) -> bool {
    let mut sent = true;
    let ids: Vec<QuestId> = client.character.quests.taken.keys().copied().collect();
    for id in ids {
        let state = client
            .character
            .quests
            .taken
            .get(&id)
            .and_then(|p| p.escort);
        // Quests are only made again for an escort under way, or one that
        // may be met where the player is.
        if state.is_none() && !(arrived && at_a_deepest_level(client)) {
            continue;
        }
        let Some(quest) = cache::quest(world, id) else {
            continue;
        };
        sent &= keep_one(client, world, &quest, (state, size));
    }
    sent && super::escort_mood::count_time(client, world) && tell_escorts(client)
}

/// Whether the player is on the deepest level of a site (not a quest's own
/// dungeon), where escortees wait to be met.
fn at_a_deepest_level(client: &Client) -> bool {
    let place = client.visit.as_ref().and_then(|v| v.quest_place());
    place.is_some_and(|place| place.deepest && place.dungeon.is_none())
}

fn keep_one(
    client: &mut Client,
    world: &mut ServerWorld,
    quest: &Quest,
    (state, size): (Option<EscortAt>, u8),
) -> bool {
    let id = quest.id;
    let mob = escortee_id(client, id);
    let progress = &client.character.quests.taken[&id];
    let done = done_flags(quest, &progress.counts);
    let open = escort_step(quest).filter(|(i, _)| quest.open_steps(&done).contains(i));
    let (Some((step, chunk)), Some(who)) = (open, who(quest)) else {
        // Done another way (developer tools), or not an escort at all.
        if state.is_some() {
            world.take_escortee(mob);
            set_state(client, id, None);
            return crate::companions::part_escort(client, world, mob, false);
        }
        return true;
    };
    let here = client.visit.as_ref().map(|v| (v.population(), v.spot()));
    let found = world.escortee_at(mob);
    match state {
        None => {
            let place = client.visit.as_ref().and_then(|v| v.quest_place());
            let theirs = place.is_some_and(|p| p.poi.chunk == chunk && p.deepest);
            if theirs
                && found.is_none()
                && let Some((place, cell)) = waiting_cell(client, world, &who)
            {
                let escortee = made(world, client, id, &who, (cell, false));
                if world.put_escortee(place, escortee, Spot::middle_of(cell)) {
                    let spot = world
                        .escortee_at(mob)
                        .map_or(Spot::middle_of(cell), |at| at.1);
                    let at = client.visit.as_ref().map(|v| v.site_spot(spot));
                    let waiting =
                        at.map(|((site, level), spot)| EscortAt::Waiting { site, level, spot });
                    set_state(client, id, waiting);
                }
            }
            true
        }
        Some(EscortAt::Waiting { site, level, spot }) => {
            match (found, here) {
                (Some((at, them)), Some((place, me))) if at == place => {
                    if near(them, me, MEET_GAP) {
                        return super::escort_with::meet(client, world, quest, size);
                    }
                    client.quest_seen.escort.refused.remove(&id);
                    // Kept as the site's own, as areas of the wilderness don't last.
                    let at = client.visit.as_ref().map(|v| v.site_spot(them));
                    if let Some((home, spot)) = at.filter(|at| *at != ((site, level), spot))
                        && home == (site, level)
                    {
                        set_state(client, id, Some(EscortAt::Waiting { site, level, spot }));
                    }
                }
                (None, Some((place, me))) => {
                    let at = client.visit.as_ref();
                    let at = at.and_then(|v| v.spot_here((site, level), spot));
                    // In a site, anywhere on their level; in the wilderness,
                    // well inside the area the player is in.
                    let close =
                        place == (site, level) || at.is_some_and(|at| near(at, me, IN_AREA));
                    if let Some(at) = at.filter(|_| close) {
                        let escortee = made(world, client, id, &who, (at.cell(), false));
                        world.put_escortee(place, escortee, at);
                    }
                }
                _ => {}
            }
            true
        }
        Some(EscortAt::With) => super::escort_with::with(client, world, (quest, step)),
        Some(EscortAt::AtGate { x, y }) => {
            super::escort_with::at_gate(client, world, quest, ((x, y), size))
        }
    }
}

/// Where someone waits to be met on the level the player is on (or their
/// site's, set into the wilderness): its population, and a cell there from
/// the quest's own seed, clear of the stairs if there is room.
fn waiting_cell(
    client: &Client,
    world: &mut ServerWorld,
    who: &super::escortee::Who,
) -> Option<((SiteId, u32), (i64, i64))> {
    let ground = client.visit.as_ref()?.quest_ground(world)?;
    let spawn = |clear_of: &[(i64, i64)]| {
        shared::mob::chosen_spawns(who.seed, who.kind, 1, &ground.level, clear_of).pop()
    };
    let spawn = spawn(&ground.stairs).or_else(|| spawn(&[]))?;
    Some((ground.place, ground.here(spawn.position)))
}

fn near(a: Spot, b: Spot, cells: i64) -> bool {
    let (a, b) = (a.cell(), b.cell());
    (a.0 - b.0).abs().max((a.1 - b.1).abs()) <= cells
}

pub(super) fn set_state(client: &mut Client, id: QuestId, state: Option<EscortAt>) {
    if let Some(progress) = client.character.quests.taken.get_mut(&id)
        && progress.escort != state
    {
        progress.escort = state;
        client.unsaved = true;
    }
}

/// Whether someone escorted is with the player now.
pub(crate) fn has_escort_with(client: &Client) -> bool {
    (client.character.quests.taken.values()).any(|p| p.escort == Some(EscortAt::With))
}

/// The gait world map steps go at: the player's, slowed to an escort's
/// with them (owner). Escortees have no skills of their own.
pub(crate) fn world_gait(client: &Client) -> shared::movement::Gait {
    let own = shared::movement::Gait::of(&client.sheet.skills);
    match has_escort_with(client) {
        true => own.slower(shared::movement::Gait::UNSKILLED),
        false => own,
    }
}

/// Tells the client whom they escort and have with them, the gait that sets,
/// and who waits for them by a World Gate, when it changes.
fn tell_escorts(client: &mut Client) -> bool {
    let mut now = Escorting::default();
    for (&id, progress) in &client.character.quests.taken {
        match progress.escort {
            Some(EscortAt::With) => now.with.push(id),
            Some(EscortAt::AtGate { x, y }) => now.at_gates.push((id, (x, y))),
            _ => {}
        }
    }
    if client.quest_seen.escorting.as_ref() == Some(&now) {
        return true;
    }
    client.quest_seen.escorting = Some(now.clone());
    let Escorting { with, at_gates } = now;
    let gait = (!with.is_empty()).then_some(shared::movement::Gait::UNSKILLED);
    let news = QuestNews::Escort {
        gait,
        with,
        at_gates,
    };
    client.link.send(&ServerMessage::Quest(news))
}

/// Someone escorted was killed while waiting (owner): their quester's quest
/// fails. Once with them, they are knocked out instead, as any hireling.
pub(crate) fn escortee_killed(
    clients: &mut [Client],
    world: &mut ServerWorld,
    (quester, id): (shared::id::Id, QuestId),
) {
    let Some(client) = clients.iter_mut().find(|c| c.entity_id() == quester) else {
        return;
    };
    if let Some(progress) = client.character.quests.taken.get_mut(&id) {
        progress.escort = None;
    }
    bevy::log::info!("{}'s escort in quest {id:?} was killed", client.in_log());
    super::give_up::end(client, world, id, true, super::unix_now());
}

/// A quest ended (failed, given up, handed in): whoever was escorted goes.
pub(super) fn dismiss(client: &mut Client, world: &mut ServerWorld, id: QuestId) {
    let mob = escortee_id(client, id);
    world.take_escortee(mob);
    let _ = crate::companions::part_escort(client, world, mob, false);
}
