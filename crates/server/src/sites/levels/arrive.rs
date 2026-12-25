//! Where someone arrives on a level, and arriving again on the one the player is
//! on (`levels.rs`).

use shared::site::{Exit, SiteLevel};
use shared::spot::Spot;

use super::super::{Arrival, Place, Visit};
use super::{NewVisit, enter_level};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::SiteId;

/// Where an `arrival` on level `index` of site `id` puts the client: back where
/// they were only if there is still footing, and in the inn no room locked to
/// them.
pub(super) fn where_to(
    client: &Client,
    (id, index): (SiteId, u32),
    level: &SiteLevel,
    arrival: Arrival,
) -> Spot {
    let from = match arrival {
        Arrival::At(at) => {
            let (x, y) = at.cell();
            let open = super::super::inn::may_be_at(client, (id, index), (x, y));
            if open && level.level.is_walkable(x, y) {
                return at;
            }
            Exit::WorldMap
        }
        Arrival::From(from) => from,
    };
    Spot::middle_of(level.arrive(from))
}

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
