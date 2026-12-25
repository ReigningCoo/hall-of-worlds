//! Killed: off whatever map the player is on, to wake in their own bed at The
//! Way Inn (owner; `inn/waking.rs`), or on Ironman to be deleted.

use super::dev_area::forget_if_area;
use super::inn::{InnMove, gate_after_death, in_inn};
use super::leave;
use crate::ServerWorld;
use crate::connections::Client;
use crate::storage::{SiteId, VisitSave};

/// Killed: out of the site, the wilderness or the Hall, keeping what they know
/// of it, their place on the world map at its poi or where they were. They
/// wake in their own bed this same tick (`InnMove::Wake`), so the client is
/// told of no map between; one dead for good (`permanent`) goes nowhere, and
/// is deleted instead.
pub(crate) fn killed(client: &mut Client, world: &mut ServerWorld, permanent: bool) {
    client.unsaved = true;
    leave(client, world);
    // While it is still known where they are.
    let gate = gate_after_death(client, world);
    // In the inn they stay in their instance until they are moved.
    if !in_inn(client) {
        out_of_the_world(client, world);
    }
    if !permanent {
        // Later than any gate they went through or chose, so it wins.
        client.set_astrolabe(gate);
        client.inn.moving = Some(InnMove::Wake);
    }
}

/// Off their level, or out of the Hall.
fn out_of_the_world(client: &mut Client, world: &mut ServerWorld) {
    // Worked out while the visit says where in the wilderness they are.
    let here = client.world_position();
    client.character.hall = None;
    let Some(visit) = client.visit.take() else {
        return;
    };
    if visit.id.is_made_area() {
        forget_if_area(client, world, visit.id);
        // Not back to where they were before it, but as if killed there.
        let before = client.character.dev_return.take();
        if let Some(before) = before {
            client.character.world_position = before.world_position;
            came_out(client, world, before.visit);
        }
        return;
    }
    client.character.world_position = visit.poi().map_or(here, |poi| (poi.x, poi.y));
    came_out(client, world, Some(visit.save()));
}

/// Out of a quest's dungeon, if that is where they were: its hour starts.
fn came_out(client: &mut Client, world: &mut ServerWorld, was: Option<VisitSave>) {
    if let Some(site @ SiteId::Quest { .. }) = was.map(|was| was.site) {
        crate::quests::came_out(client, world, site, crate::quests::unix_now());
    }
}
