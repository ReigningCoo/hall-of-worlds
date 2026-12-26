//! What dev tools do with dark gates (`DevGates`).

use bevy::prelude::*;
use shared::dark_gate::{GateState, PlanetGates};
use shared::hall::GateAddress;
use shared::protocol::DevGates;

use super::tell::near_in_hall;
use crate::ServerWorld;
use crate::connections::Client;

/// Does what a dev tool asks. `false` if the client has gone.
pub(crate) fn dev_gates(client: &mut Client, world: &ServerWorld, ask: DevGates) -> bool {
    match ask {
        DevGates::Relight => {
            match dark_one(client, world).filter(|&gate| world.dark_gates.relight(gate)) {
                Some(gate) => info!("Dev tools relit Hall gate {}", gate.place().number()),
                None => info!("Dev tools found no dark gate to relight"),
            }
            client.endgame.look_at = 0;
            true
        }
        DevGates::Skip { ticks } => {
            world.dark_gates.skip(ticks);
            client.endgame.look_at = 0;
            true
        }
        DevGates::Won(won) => client.set_won(won),
        DevGates::Runes(all) => client.know_runes(all, world.action_clock.ticks()),
        DevGates::DialKey => client.key_dialled(),
    }
}

/// The dark gate Relight Dark Gate means: the nearest in the Hall, or the
/// player's planet's, however far off.
fn dark_one(client: &Client, world: &ServerWorld) -> Option<GateAddress> {
    let is_dark = |gate: &GateAddress| world.dark_gates.state(*gate) == GateState::Dark;
    if let (None, Some(at)) = (&client.visit, client.character.hall) {
        let x = at.cell().0;
        return near_in_hall(x)
            .filter(is_dark)
            .min_by_key(|gate| (shared::hall::wrap_x(x) - gate.place().x()).abs());
    }
    let planet = GateAddress::for_world(world.seed, 0)?.seed();
    match world.dark_gates.on_planet(planet) {
        PlanetGates::Dark(entrance) => GateAddress::for_world(world.seed, entrance),
        _ => None,
    }
}
