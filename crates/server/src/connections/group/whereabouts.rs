//! Telling members where their mates are on the same level or world map, for
//! the minimap's dots (`GroupNews::Where`): a mate's move a few times a second
//! at most (`MOVE_TICKS` since moves were last told), coming onto or leaving
//! the player's map at once.

use shared::group::GroupNews;
use shared::id::Id;
use shared::protocol::ServerMessage;
use shared::spot::Spot;
use shared::world::WorldId;
use std::collections::BTreeMap;

use super::find;
use super::groups::Groups;
use crate::connections::Client;
use crate::storage::SiteId;

/// Ticks between telling a mate's moves (20 a second: 4 times a second).
pub(super) const MOVE_TICKS: u64 = 5;

/// The map someone is on, as far as dots go: never the Hall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    WorldMap(WorldId),
    Level(WorldId, SiteId, u32),
}

/// What a client was told: where each mate was last told to be, by their id
/// (with the map then), and the tick moves were last told on.
#[derive(Default)]
pub(super) struct Told {
    at: BTreeMap<Id, (Place, Spot)>,
    moves_at: Option<u64>,
}

/// Tells every member online where their mates are, as above.
pub(super) fn tell_whereabouts(clients: &mut [Client], groups: &Groups, tick: u64) {
    for group in groups.all.values() {
        let online: Vec<(usize, Id)> = (group.seats.iter())
            .filter_map(|seat| find(clients, seat.id).map(|j| (j, seat.id)))
            .collect();
        for &(a, _) in &online {
            let mine = place_of(&clients[a]);
            let mut news = Vec::new();
            let Told {
                at: mut told,
                moves_at,
            } = std::mem::take(&mut clients[a].group.told_where);
            let moves_due = moves_at.is_none_or(|at| tick >= at + MOVE_TICKS);
            for &(b, id) in online.iter().filter(|(b, _)| *b != a) {
                let theirs = whereabouts(&clients[b]).filter(|(place, _)| Some(*place) == mine);
                match (theirs, told.get(&id)) {
                    (None, None) => {}
                    (None, Some(_)) => {
                        told.remove(&id);
                        news.push((id, None));
                    }
                    (Some(now), was) if was == Some(&now) => {}
                    // A move waits its turn; a new map is told at once.
                    (Some(now), Some(was)) if was.0 == now.0 && !moves_due => {}
                    (Some(now), _) => {
                        told.insert(id, now);
                        news.push((id, Some(now.1)));
                    }
                }
            }
            // Mates offline or out of the group: gone from the map.
            let here = |id: &Id| online.iter().any(|(_, other)| other == id);
            for id in told
                .keys()
                .filter(|id| !here(id))
                .copied()
                .collect::<Vec<_>>()
            {
                told.remove(&id);
                news.push((id, None));
            }
            clients[a].group.told_where = Told {
                at: told,
                moves_at: if moves_due { Some(tick) } else { moves_at },
            };
            for (who, spot) in news {
                let news = GroupNews::Where { who, spot };
                clients[a].link.send(&ServerMessage::Group(news));
            }
        }
    }
}

/// Forgets what a client out of any group was told (it forgets them too).
pub(super) fn forget_outside(clients: &mut [Client], groups: &Groups) {
    for client in clients.iter_mut() {
        if !client.group.told_where.at.is_empty() && groups.of(client.entity_id()).is_none() {
            client.group.told_where = Told::default();
        }
    }
}

/// The map the player is on, if one with dots.
fn place_of(client: &Client) -> Option<Place> {
    let world = client.world?;
    match &client.visit {
        Some(visit) => Some(Place::Level(world, visit.id(), visit.index())),
        None if client.character.hall.is_some() => None,
        None => Some(Place::WorldMap(world)),
    }
}

/// Where the player is, as their mates are told: in the map's measure, and
/// not while in their own rooms at The Way Inn (their own copy).
fn whereabouts(client: &Client) -> Option<(Place, Spot)> {
    let place = place_of(client)?;
    let spot = match &client.visit {
        Some(visit) => visit.spot(),
        None => {
            let (x, y) = client.world_position();
            Spot::new(x, y)
        }
    };
    let level = client.visit.as_ref().map(|visit| visit.population());
    let cell = client.visit.as_ref().map(|visit| visit.position());
    let hidden = cell.is_some_and(|at| crate::sites::hidden_in_own_room(level, at));
    (!hidden).then_some((place, spot))
}
