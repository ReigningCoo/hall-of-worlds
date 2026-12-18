//! Companions kept at The Way Inn seen in their owner's room (companions
//! plan PR 5): while the owner is upstairs in the inn, each stands where
//! `shared::inn::KeptSpots` puts it (a pet in its basket, a hireling beside
//! its bed), and each waiting there (companions' home plan PR 1) on a free
//! floor cell of the rooms (`shared::inn::waiting_spots`), staying there,
//! seen by its owner alone (`Mob::seen_by`), as nobody else sees into
//! anyone's own room. Anywhere else it is on no level.

use shared::companion::CompanionKind;
use shared::id::Id;
use shared::inn::{KeptSpots, waiting_spots};
use shared::spot::Spot;

use super::Kept;
use super::inn::own_pieces;
use super::keep::made;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// Where the client's kept companions are seen now: upstairs in the inn's
/// instance they are in, and a cell for each kept one there is a bed or
/// basket for, and for as many waiting ones as there is free floor for.
/// `None` anywhere else.
pub(super) type RoomCells = ((SiteId, u32), Vec<(Id, (i64, i64))>);

/// The client's kept companions' cells (`RoomCells`), if they are upstairs
/// in the inn.
pub(super) fn room_cells(client: &Client, world: &ServerWorld) -> Option<RoomCells> {
    let visit = client.visit.as_ref()?;
    let level = visit.inn_upstairs()?;
    let spots = KeptSpots::of(level, &own_pieces(client, world));
    let (mut beds, mut baskets) = (spots.beds.into_iter(), spots.baskets.into_iter());
    let kept = (client.companions.kept.iter()).filter(|kept| kept.save.at_inn);
    let mut cells: Vec<(Id, (i64, i64))> = kept
        .filter_map(|kept| {
            let cell = match kept.save.companion.kind {
                CompanionKind::Pet => baskets.next(),
                _ => beds.next(),
            };
            Some((kept.save.companion.id, cell?))
        })
        .collect();
    // Waiting ones may stand by a bed nobody is kept in.
    let taken: Vec<(i64, i64)> = cells.iter().map(|&(_, cell)| cell).collect();
    let waiting: Vec<Id> = (client.companions.kept.iter())
        .filter(|kept| kept.save.waiting && !kept.save.at_inn)
        .map(|kept| kept.save.companion.id)
        .collect();
    let free = waiting_spots(level, client.inn.tiers, &taken, waiting.len());
    cells.extend(waiting.into_iter().zip(free));
    Some((visit.population(), cells))
}

/// Puts kept companion `kept` on its cell in `room` (taken from wherever it
/// is, from being held, or made again from its save), or takes it off any
/// level when it has no cell there. Its cell, if it has one.
pub(super) fn keep_in_room(
    world: &mut ServerWorld,
    kept: &mut Kept,
    room: Option<&RoomCells>,
    at: (i64, i64),
) -> Option<(i64, i64)> {
    let id = kept.save.companion.id;
    kept.held = None;
    let found = world.escortee_at(id).map(|(place, _)| place);
    let cell = room.and_then(|(place, cells)| {
        let cell = cells.iter().find(|(one, _)| *one == id)?.1;
        Some((*place, cell))
    });
    let Some((place, cell)) = cell else {
        if found.is_some() {
            world.take_escortee(id);
        }
        return None;
    };
    if found != Some(place) {
        let mob = match found {
            Some(_) => world.take_escortee(id),
            None => None,
        };
        let mob = mob.unwrap_or_else(|| made(world, kept, at, cell));
        world.put_escortee(place, mob, Spot::middle_of(cell));
    }
    Some(cell)
}
