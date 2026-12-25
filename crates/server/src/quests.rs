//! Quests on the server (`shared::quest` makes them from each town's seed):
//! what givers offer each character, taking, giving up, failing and handing
//! in quests, steps moving on from kills and arrivals, standing in towns, and
//! what clients are told (`shared::protocol::QuestAsk`, `QuestNews`). A
//! character's quests are kept per planet in `storage::QuestBook`.

mod accept;
mod ahead;
mod alms;
mod arrivals;
mod ask;
mod boss_kill;
mod boss_signs;
mod bosses;
mod cache;
mod camps;
mod clock;
#[cfg(feature = "debug-api")]
pub(crate) mod debug_api;
mod dots;
mod drops;
mod dungeon;
mod dungeon_dots;
mod dungeon_entrance;
mod dungeon_reset;
mod dungeon_share;
mod escort;
mod escort_dots;
mod escort_look;
mod escort_mood;
mod escort_with;
mod escortee;
mod finds;
mod follow;
mod from_inn;
mod give_up;
mod herbs;
mod hirelings;
mod left_copies;
mod log;
mod needs;
mod offers;
mod parcels;
mod planet_log;
mod planets;
mod prize;
mod progress;
mod stage_door;
mod standing;
mod turn_in;
pub(crate) mod tutorial;

pub(crate) use accept::accept_quest;
pub(crate) use alms::copper_in;
pub(crate) use ask::answer_quest;
pub(crate) use bosses::boss_quest;
pub(crate) use cache::{Remembered, TownQuests};
pub(crate) use camps::is_cleared as camp_cleared;
#[cfg(test)]
pub(crate) use clock::held::HeldClock;
pub(crate) use clock::unix_now;
pub(crate) use dungeon::{came_out, dungeon_of, dungeon_poi, enter as enter_dungeon};
pub(crate) use dungeon_entrance::{entrance_in, entrance_near, entrance_wanted};
pub(crate) use dungeon_share::{Copies, credit_mates, note_copies};
pub(crate) use escort::{escortee_killed, world_gait};
pub(crate) use escort_look::world_look as escort_on_world_map;
pub(crate) use finds::{Find, find_here, find_spot, picked_up};
pub(crate) use follow::{Seen, follow, killed};
pub(crate) use from_inn::answer_from_inn;
pub(crate) use hirelings::{board_today, note_hired, tell_board};
pub(crate) use left_copies::{clear_left_copies, forget_copies};
pub(crate) use planet_log::answer_planet_logs;
pub(crate) use standing::{gave, standing, tipped, traded_in};
pub(crate) use tutorial::{TutorialState, read_note};

use shared::poi::ChunkPos;
use shared::protocol::{QuestNews, ServerMessage};
use shared::quest::Quest;

use crate::ServerWorld;
use crate::connections::Client;

/// The most quests a character may have taken on one planet, dailies too
/// (owner: about 20).
pub(crate) const MOST_TAKEN: usize = 20;

/// Which of a quest's steps are done, from how far along each is.
pub(crate) fn done_flags(quest: &Quest, counts: &[u32]) -> Vec<bool> {
    (quest.steps.iter().enumerate())
        .map(|(i, step)| counts.get(i).copied().unwrap_or(0) >= step.count.unwrap_or(1))
        .collect()
}

/// Tells the client the markers over a town's doors, if the player is in that
/// town. `false` if it has gone.
pub(crate) fn tell_markers(
    client: &mut Client,
    world: &mut ServerWorld,
    town: ChunkPos,
    now: i64,
) -> bool {
    if client.quest_seen.town() != Some(town) {
        return true;
    }
    send_markers(client, world, town, now)
}

/// Sends the markers over a town's doors. `false` if the client has gone.
fn send_markers(client: &mut Client, world: &mut ServerWorld, town: ChunkPos, now: i64) -> bool {
    let markers = offers::town_markers(client, world, town, now);
    client
        .link
        .send(&ServerMessage::Quest(QuestNews::Markers { town, markers }))
}

#[cfg(test)]
mod asks_tests;
#[cfg(test)]
mod boss_tests;
#[cfg(test)]
mod camps_tests;
#[cfg(test)]
mod chain_tests;
#[cfg(test)]
mod dots_tests;
#[cfg(test)]
mod drops_tests;
#[cfg(test)]
mod dungeon_share_tests;
#[cfg(test)]
mod dungeon_tests;
#[cfg(test)]
mod escort_hireling_tests;
#[cfg(test)]
mod escort_tests;
#[cfg(test)]
mod extras_tests;
#[cfg(test)]
mod finds_tests;
#[cfg(test)]
mod herb_tests;
#[cfg(test)]
mod hidden_tests;
#[cfg(test)]
mod hired_tests;
#[cfg(test)]
mod log_tests;
#[cfg(test)]
mod parcel_tests;
#[cfg(test)]
mod planets_tests;
#[cfg(test)]
mod prize_tests;
#[cfg(test)]
mod set_in_tests;
#[cfg(test)]
mod stage_tests;
#[cfg(test)]
mod tests;
