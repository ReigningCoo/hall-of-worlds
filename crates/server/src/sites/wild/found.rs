//! When a poi stops being secret in the wilderness: on its way in being seen
//! (its entrance, or the way down into one entered from above), or the
//! player stepping inside its cutout (owner); on the world map, by walking
//! near it (`found_on_map`). The client is told ("Found") for anything but a
//! town, which everyone knows of, its border is sent now that it may be
//! shown, and the world map sends its chunk again.

use shared::poi::{ChunkPos, PoiKind, within_squared};
use shared::protocol::ServerMessage;

use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::{Place, SetIn, Visit};
use crate::world_map::knows_of;

/// The pois set in whose way in is among the `cells` just seen.
pub(in crate::sites) fn found_by_sight(
    client: &mut Client,
    visit: &Visit,
    cells: &[(i64, i64)],
) -> bool {
    let Place::Wilderness { cutouts, .. } = &visit.place else {
        return true;
    };
    let seen = |set_in: &&SetIn| set_in.entrance.is_some_and(|at| cells.contains(&at));
    let found: Vec<&SetIn> = cutouts.iter().filter(seen).collect();
    learn(client, cutouts, &found)
}

/// The poi whose cutout the player stands in, after a step.
pub(in crate::sites) fn found_by_standing(client: &mut Client) -> bool {
    let Some(visit) = client.visit.take() else {
        return true;
    };
    let mut sent = true;
    if let Place::Wilderness {
        cutouts,
        in_poi: Some(_),
        ..
    } = &visit.place
    {
        let here = cutouts.iter().find(|set_in| set_in.takes(visit.position()));
        sent = learn(client, cutouts, &Vec::from_iter(here));
    }
    client.visit = Some(visit);
    sent
}

/// The hidden pois whose middles are within the distance whose square is
/// `reach_squared` of the player on the world map (`search::find_reach_squared`:
/// `poi::FIND_DISTANCE` walking past, further while searching).
pub(crate) fn found_on_map(client: &mut Client, world: &ServerWorld, reach_squared: i64) -> bool {
    let (x, y) = client.world_position();
    let distance = reach_squared.max(0).isqrt() + 1;
    let area = ((x - distance, y - distance), (x + distance, y + distance));
    let near = world.pois.chunks_in_area(area.0, area.1).into_iter();
    let found: Vec<_> = near
        .filter_map(|chunk| world.pois.in_chunk(chunk))
        .filter(|poi| within_squared(poi, (x, y), reach_squared, world.width))
        .collect();
    let mut sent = true;
    for poi in found {
        sent &= learn_one(client, poi.chunk, poi.kind).1;
    }
    sent
}

/// Marks each of `found` known, if the character didn't know of it, and
/// tells the client.
fn learn(client: &mut Client, cutouts: &[SetIn], found: &[&SetIn]) -> bool {
    let (mut learnt, mut sent) = (false, true);
    for set_in in found {
        let (new, told) = learn_one(client, set_in.chunk, set_in.kind);
        learnt |= new;
        sent &= told;
    }
    sent && (!learnt || send_borders(client, cutouts))
}

/// Marks the poi of `kind` in `chunk` known, if the character didn't know of
/// it, and tells the client: whether it was learnt now, and `false` second if
/// the client has gone.
fn learn_one(client: &mut Client, chunk: ChunkPos, kind: PoiKind) -> (bool, bool) {
    let known = client.character.pois.entry(chunk).or_default();
    if known.known || known.visited {
        return (false, true);
    }
    known.known = true;
    client.unsaved = true;
    // Already shown where every poi is (`Client::reveal_pois`).
    if client.reveal_pois {
        return (true, true);
    }
    // The world map's chunk shows it from now on.
    client.world_chunks.remove(&chunk);
    let told = kind.is_town() || client.link.send(&ServerMessage::PoiFound { kind });
    (true, told)
}

/// The cells round the pois set in that the player knows of (a ring round a
/// secret one would give it away).
pub(in crate::sites) fn send_borders(client: &Client, cutouts: &[SetIn]) -> bool {
    let known = cutouts
        .iter()
        .filter(|set_in| knows_of(client, set_in.chunk, set_in.kind));
    let cells = known.flat_map(|set_in| set_in.border.iter().copied());
    client.link.send(&ServerMessage::Borders(cells.collect()))
}
