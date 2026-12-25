//! A player relighting their planet's dark gate, beside it in the wilderness
//! where its guards are (`ClientMessage::Relight`): it takes them
//! `RELIGHT_TICKS`, and moving, being hurt or calling it off stops it
//! (`Client::stop_collecting`). Everything is checked again at the end, so of
//! two at it together the first to finish relights it, once.

use bevy::prelude::*;
use shared::dark_gate::{PlanetGates, RELIGHT_REACH, RELIGHT_TICKS};
use shared::hall::GateAddress;
use shared::protocol::{Busy, GateNews, RelightNews, ServerMessage};

use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::connections::Client;

/// Begins relighting the dark gate the player is beside, if there is one and
/// nothing else is under way: whether the client is still there, and what it
/// cost.
pub(crate) fn start_relight(client: &mut Client, world: &ServerWorld) -> (bool, u32) {
    if client.fight.pending.is_some() {
        debug!("Not relighting: already winding up");
        return (true, 0);
    }
    let Some(gate) = dark_beside(client, world) else {
        debug!("Not relighting: beside no dark gate");
        return (client.tell_relight(RelightNews::NotDark), 0);
    };
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Relight(gate),
        lands_at: world.action_clock.ticks() + RELIGHT_TICKS,
    });
    let ticks = RELIGHT_TICKS as u32;
    let stayed = client.tell_busy(Busy::Relight, ticks)
        && client.tell_relight(RelightNews::Started { ticks });
    let cost = (RELIGHT_TICKS * u64::from(client.speed)).min(u64::from(u32::MAX));
    (stayed, cost as u32)
}

/// The time is up: `gate` is relit for everyone, if the player is still
/// beside it and it is still dark. `false` if the client has gone.
pub(crate) fn land_relight(client: &mut Client, world: &ServerWorld, gate: GateAddress) -> bool {
    let done = dark_beside(client, world) == Some(gate) && world.dark_gates.relight(gate);
    if !done {
        return client.tell_relight(RelightNews::NotDark);
    }
    let number = gate.place().number();
    info!("{} relit Hall gate {number}", client.in_log());
    client.endgame.look_at = 0;
    client.tell_relight(RelightNews::Done)
}

impl Client {
    /// Tells the player their relighting was stopped, and everyone who sees
    /// them that they are no longer at it. `false` if the client has gone.
    pub(crate) fn tell_relight_stopped(&mut self) -> bool {
        self.tell_busy(Busy::Relight, 0) && self.tell_relight(RelightNews::Stopped)
    }

    /// Tells the player how their relighting goes. `false` if the client has
    /// gone.
    pub(crate) fn tell_relight(&self, news: RelightNews) -> bool {
        self.link
            .send(&ServerMessage::Gates(GateNews::Relight(news)))
    }
}

/// The dark gate the player is within `RELIGHT_REACH` of, in the wilderness.
fn dark_beside(client: &Client, world: &ServerWorld) -> Option<GateAddress> {
    let visit = client
        .visit
        .as_ref()
        .filter(|visit| visit.is_wilderness())?;
    let planet = GateAddress::for_world(world.seed, 0)?.seed();
    let PlanetGates::Dark(entrance) = world.dark_gates.on_planet(planet) else {
        return None;
    };
    let (px, py) = world.gate_position(entrance)?;
    let wild = &world.wilderness.wild;
    let (gate_x, gate_y) = wild.centre_of(px, py);
    let (x, y) = visit.position();
    // East-west, the nearer way round the planet.
    let across = (gate_x - x).rem_euclid(wild.width());
    let near =
        across.min(wild.width() - across) <= RELIGHT_REACH && (gate_y - y).abs() <= RELIGHT_REACH;
    near.then(|| GateAddress::for_world(world.seed, entrance))?
}

#[cfg(test)]
mod tests;
