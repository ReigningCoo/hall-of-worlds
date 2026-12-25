//! Telling each player of the broken gates near enough to be drawn, about once
//! a second and only when something has changed; and sending whoever sees a
//! dark one to ask Garrick about it (`seen.rs`).

use bevy::prelude::*;
use shared::dark_gate::{GateState, PlanetGates};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::hall::{GateAddress, GatePlace, WALKWAY_ROWS};
use shared::protocol::{BrokenGate, GateNews, ServerMessage, WORLD_MAP_SIGHT};

use crate::connections::group::playing;
use crate::connections::{Client, Connections, for_each_world};
use crate::{ServerWorld, ServerWorlds};

/// How far along the Hall broken gates are told, in tiles: past the furthest
/// a client draws at the top of its screen (about 72), and as far as anyone
/// walks before being told again.
const HALL_REACH: i64 = 100;

/// The rows the Hall's gates stand in.
const GATE_ROWS: [i64; 2] = [-1, WALKWAY_ROWS];

/// Every tick: tells everyone whose broken gates have changed.
pub(crate) fn tell_of_gates(
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) {
    for_each_world(connections.clients_mut(), &mut worlds, |clients, world| {
        for client in clients.iter_mut().filter(|client| playing(client)) {
            tell(client, world);
        }
    });
}

pub(super) fn tell(client: &mut Client, world: &ServerWorld) {
    client.leave_astrolabe();
    let (now, map) = (world.action_clock.ticks(), client.map);
    let told = &client.endgame;
    if told.told.is_some() && told.told_on == map && now < told.look_at {
        return;
    }
    client.tell_if_held_back();
    let near = broken_near(client, world);
    client.endgame.look_at = now + ACTION_TICKS_PER_SECOND as u64;
    client.endgame.told_on = map;
    if super::seen::sees_dark(client, world, &near) {
        crate::quests::tutorial::ask_about_gates(client);
    }
    super::astrolabe::tell_astrolabe(client, world);
    if client.endgame.told.as_ref() != Some(&near) {
        client
            .link
            .send(&ServerMessage::Gates(GateNews::Near(near.clone())));
        client.endgame.told = Some(near);
    }
}

/// The broken gates near enough to the player to be drawn.
pub(super) fn broken_near(client: &Client, world: &ServerWorld) -> Vec<BrokenGate> {
    let open = client.past_dark_gates();
    let broken = |address: GateAddress| {
        let state = world.dark_gates.state(address);
        (state != GateState::Working).then(|| BrokenGate {
            place: address.place().number(),
            state,
            open: open || state != GateState::Dark,
        })
    };
    match (&client.visit, client.character.hall) {
        // Under a roof, or in the inn.
        (Some(visit), _) if !visit.is_wilderness() => Vec::new(),
        (None, Some(at)) => near_in_hall(at.cell().0).filter_map(broken).collect(),
        _ => on_land(client, world)
            .and_then(broken)
            .into_iter()
            .collect(),
    }
}

/// The gates of the Hall within `HALL_REACH` of its tile `x`.
pub(super) fn near_in_hall(x: i64) -> impl Iterator<Item = GateAddress> {
    (x - HALL_REACH..=x + HALL_REACH)
        .flat_map(|x| GATE_ROWS.map(|y| GatePlace::at(x, y)))
        .flatten()
        .map(GatePlace::address)
}

/// The broken gate of the player's planet, if there is one within sight on
/// its world map.
fn on_land(client: &Client, world: &ServerWorld) -> Option<GateAddress> {
    let planet = GateAddress::for_world(world.seed, 0)?.seed();
    let entrance = match world.dark_gates.on_planet(planet) {
        PlanetGates::Dark(entrance) | PlanetGates::Recovering { entrance, .. } => entrance,
        PlanetGates::AllWorking => return None,
    };
    // Not there at all on a planet with hardly any land.
    let (gate_x, gate_y) = world.gate_position(entrance)?;
    let (x, y) = client.world_position();
    let across = (gate_x - x).rem_euclid(world.width);
    let near = across.min(world.width - across) <= WORLD_MAP_SIGHT
        && (gate_y - y).abs() <= WORLD_MAP_SIGHT;
    near.then(|| GateAddress::for_world(world.seed, entrance))?
}
