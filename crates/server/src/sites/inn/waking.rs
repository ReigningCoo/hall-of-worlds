//! Waking in their own bed after dying (owner): where in the inn that is, and
//! where stepping out of the inn afterwards goes.

use shared::hall::{GateAddress, GatePlace};
use shared::inn::{UPSTAIRS, waking_cell, welcome};
use shared::spot::Spot;

use super::{InnMove, front_of_nearest_way, way_beside};
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::{LevelSave, SiteId, VisitSave};

/// Where the client wakes upstairs: beside the bed of the own room they have,
/// its things being `room`.
pub(super) fn waking_spot(client: &Client, room: &LevelSave) -> Spot {
    let cell = waking_cell(client.inn.tiers, &room.placed);
    Spot::middle_of(cell.unwrap_or_else(|| welcome().start))
}

impl Client {
    /// Killed but not yet moved to their bed: where they are saved as being, so
    /// that coming back after a crash or a lost connection wakes them there.
    pub(crate) fn waking_visit(&self) -> Option<VisitSave> {
        let Some(InnMove::Wake { .. }) = self.inn.moving else {
            return None;
        };
        Some(VisitSave {
            site: SiteId::Inn,
            level: UPSTAIRS,
            position: waking_spot(self, &self.inn.room),
            from_wilderness: false,
        })
    }
}

/// Where leaving the inn goes for someone killed where they are now: where it
/// already did if that is in the inn, in front of the way in nearest them if in
/// the Hall, else beside a gate of the planet they were killed on.
pub(in crate::sites) fn way_back_after_death(client: &Client, world: &ServerWorld) -> Spot {
    if super::in_inn(client)
        && let Some(back) = client.character.inn_return
    {
        return back;
    }
    // From a made area, as from where they were before it.
    let made = client.visit.as_ref().is_some_and(|v| v.id.is_made_area());
    let before = client.character.dev_return.as_ref().filter(|_| made);
    let hall = match before {
        Some(before) => before.hall.filter(|_| before.visit.is_none()),
        None => client.character.hall.filter(|_| client.visit.is_none()),
    };
    if let Some(at) = hall {
        return front_of_nearest_way(at);
    }
    let at = before.map_or_else(|| client.world_position(), |before| before.world_position);
    Spot::middle_of(way_beside(gate_back(client, world, at)))
}

/// The gate to step out beside to get back to `at` on the world map: the
/// nearest that lets them through, one they have been through before if any
/// (Claude: they know the way from it). The Hall's first gate for a world that
/// isn't one of the Hall's.
fn gate_back(client: &Client, world: &ServerWorld, at: (i64, i64)) -> GatePlace {
    let gates = &world.pois.world_gates().gates;
    let open = (gates.iter().enumerate()).filter_map(|(entrance, gate)| {
        let address = GateAddress::for_world(world.seed, u8::try_from(entrance).ok()?)?;
        let crosses = client.can_cross(&world.dark_gates, address);
        crosses.then(|| (address.place(), (gate.x, gate.y)))
    });
    open.min_by_key(|&(place, gate)| {
        let across = (gate.0 - at.0).rem_euclid(world.width);
        let (dx, dy) = (across.min(world.width - across), gate.1 - at.1);
        let new = !client.has_been_through(place);
        (new, dx * dx + dy * dy)
    })
    .map_or(GatePlace::from_number(0), |(place, _)| place)
}

#[cfg(test)]
mod tests;
