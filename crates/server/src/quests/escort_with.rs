//! Someone escorted with their quester, as a quest hireling (companions plan
//! PR 14): joining when met if a hireling slot is free (told once while near
//! if not), made again as a companion after logging in, staying behind
//! rather than leave their planet, waiting where they left it until their quester
//! comes back out of it, and home once in the giver's town.

use shared::companion::{HIRED_MORALE, Morale};
use shared::quest::Quest;

use super::escort::{MEET_GAP, set_state};
use super::escortee::{escortee_id, who};
use crate::ServerWorld;
use crate::companions::{Joining, has_escort, join_escort};
use crate::connections::Client;
use crate::storage::EscortAt;

/// The player has come near someone waiting: they join, or the player is
/// told once why they can't (in a group of `size` at most). `false` if the
/// client has gone.
pub(super) fn meet(client: &mut Client, world: &mut ServerWorld, quest: &Quest, size: u8) -> bool {
    let id = quest.id;
    match join(client, world, quest, size) {
        Ok(()) => {
            world.take_escortee(escortee_id(client, id));
            set_state(client, id, Some(EscortAt::With));
            client.quest_seen.escort.refused.remove(&id);
            true
        }
        Err(_) if client.quest_seen.escort.refused.contains(&id) => true,
        Err(why) => {
            client.quest_seen.escort.refused.insert(id);
            let news = shared::companion::CompanionNews::Refused(why);
            client
                .link
                .send(&shared::protocol::ServerMessage::Companion(news))
        }
    }
}

/// Someone following: made again as a companion if they aren't one yet
/// (after logging in), left behind if the player has gone off their planet,
/// home once in the giver's town.
pub(super) fn with(
    client: &mut Client,
    world: &mut ServerWorld,
    (quest, step): (&Quest, usize),
) -> bool {
    let id = quest.id;
    let mob = escortee_id(client, id);
    // Into the Hall (or anywhere else off the planet): they stay behind.
    if client.character.hall.is_some() || client.inn.from.is_some() {
        let (x, y) = client.world_position();
        set_state(client, id, Some(EscortAt::AtGate { x, y }));
        return crate::companions::part_escort(client, world, mob, true);
    }
    // They were with them already, so they come whatever the room now.
    if !has_escort(client, mob) && join(client, world, quest, u8::MAX).is_err() {
        bevy::log::warn!("{}'s escort in {id:?} couldn't rejoin", client.in_log());
    }
    let home = client.visit.as_ref().and_then(|v| v.quest_place());
    if home.is_some_and(|p| p.poi.chunk == id.town && p.dungeon.is_none()) {
        set_state(client, id, None);
        return crate::companions::part_escort(client, world, mob, false)
            && super::progress::escorted_home(client, world, id, step);
    }
    true
}

/// Someone waiting by the World Gate at `gate`: they join again once the
/// player is back on the world map beside it. `false` if the client has
/// gone.
pub(super) fn at_gate(
    client: &mut Client,
    world: &mut ServerWorld,
    quest: &Quest,
    (gate, size): ((i64, i64), u8),
) -> bool {
    let on_map =
        client.visit.is_none() && client.character.hall.is_none() && client.inn.from.is_none();
    let (x, y) = client.world_position();
    let dx = (gate.0 - x).rem_euclid(world.width);
    let beside = dx.min(world.width - dx) <= MEET_GAP && (gate.1 - y).abs() <= MEET_GAP;
    if on_map && beside {
        return meet(client, world, quest, size);
    }
    client.quest_seen.escort.refused.remove(&quest.id);
    true
}

/// Someone escorted joins the player as a quest hireling, with the morale
/// their quest kept.
fn join(
    client: &mut Client,
    world: &ServerWorld,
    quest: &Quest,
    size: u8,
) -> Result<(), shared::companion::CompanionRefusal> {
    let Some(who) = who(quest) else {
        return Ok(());
    };
    let progress = client.character.quests.taken.get(&quest.id);
    let morale = progress
        .and_then(|p| p.escort_morale)
        .unwrap_or(HIRED_MORALE);
    let joining = Joining {
        id: escortee_id(client, quest.id),
        name: who.name,
        creature: who.kind,
        gender: who.gender,
        seed: who.seed,
        morale: Morale::new(morale),
    };
    join_escort(client, world, joining, size)
}
