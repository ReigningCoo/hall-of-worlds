//! Arriving again on the level the player is on (`levels.rs`).

use super::super::{Arrival, Place, Visit};
use super::{NewVisit, enter_level};
use crate::ServerWorld;
use crate::connections::Client;

/// Sends the level the player is on again, as if arriving where they stand.
pub(in crate::sites) fn arrive_again(client: &mut Client, world: &mut ServerWorld) -> bool {
    let Some(visit) = client.visit.take() else {
        return true;
    };
    let from_wilderness = visit.came_from_wilderness();
    let Visit {
        place,
        id,
        index,
        position,
        ..
    } = visit;
    let Place::Site { poi, site, .. } = place else {
        return super::super::wild::enter_wilderness(client, world, position);
    };
    let new = NewVisit {
        poi,
        id,
        site: *site,
        from_wilderness,
    };
    enter_level(client, world, new, index, Arrival::At(position), false)
}
