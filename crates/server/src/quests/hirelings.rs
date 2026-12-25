//! Hireling boards at town Inns and Taverns (companions plan PR 10): who is
//! on one today (`shared::companion::board`, by the world's game day), less
//! those already hired by anyone, told after `QuestAsk::Talk` at its door.
//! Hiring is the server's `companions` (`hire.rs`).

use shared::companion::Board;
use shared::companion::board::{board, has_board, world_day};
use shared::poi::{ChunkPos, Poi};
use shared::protocol::{QuestNews, ServerMessage};

use super::cache;
use crate::ServerWorld;
use crate::connections::Client;

/// The board at `building` of the town in `town` today, without those hired;
/// `None` if it has none.
pub(crate) fn board_today(world: &mut ServerWorld, town: ChunkPos, building: u16) -> Option<Board> {
    let found = cache::town(world, town)?;
    let look = found.buildings.iter().find(|look| look.id == building)?;
    if !has_board(look.kind) {
        return None;
    }
    let day = world_day(world.minutes().max(0.0) as u64);
    let hired = &world.quests.hired;
    // Clients are sent the seeds their bodies are rolled from.
    let poi = Poi {
        seed: world.pois.apart(found.poi.seed),
        ..found.poi
    };
    let hirelings = board(&poi, building, look.kind, day)
        .into_iter()
        .filter(|hireling| !hired.contains(&(town, building, day, hireling.slot)))
        .collect();
    Some(Board {
        town,
        building,
        day,
        hirelings,
    })
}

/// Notes slot `slot` of a board on `day` hired, gone for everyone, and
/// saves it with the world; days before it are forgotten.
pub(crate) fn note_hired(
    world: &mut ServerWorld,
    town: ChunkPos,
    building: u16,
    (day, slot): (u64, u8),
) {
    let hired = &mut world.quests.hired;
    hired.retain(|&(_, _, on, _)| on >= day);
    hired.insert((town, building, day, slot));
    world.save_world();
    // With whoever hired them.
    world.save_soon = true;
}

/// Tells the client the board at `building`, if it has one. `false` if the
/// client has gone.
pub(crate) fn tell_board(
    client: &mut Client,
    world: &mut ServerWorld,
    town: ChunkPos,
    building: u16,
) -> bool {
    match board_today(world, town, building) {
        Some(found) => client
            .link
            .send(&ServerMessage::Quest(QuestNews::Hirelings(found))),
        None => true,
    }
}
