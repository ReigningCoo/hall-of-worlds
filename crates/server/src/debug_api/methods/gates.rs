//! `server.gates`: dark gates as they are now for a player, and moving them on
//! in time. Never the server's secret, nor what goes dark next.

use bevy::prelude::*;
use serde::Deserialize;
use shared::hall::GateAddress;
use shared::rune::teach;

use super::super::{BrpResult, Value, json, params, refused};
use crate::{Connections, ServerWorlds};

#[derive(Deserialize)]
pub(super) struct GatesParams {
    /// Which connected player, in `server.state`'s order.
    #[serde(default)]
    player: usize,
    /// Ticks of action time to move every gate on by first.
    skip: Option<u32>,
    /// Runes their character is to know, by number (0 to 31).
    #[serde(default)]
    learn: Vec<u8>,
    /// Whether their character has won, from now on.
    won: Option<bool>,
}

/// `server.gates { "player": 0, "skip": 1200, "learn": [3, 17], "won": true }`:
/// the gates of the player's planet, the last of them relit, and the runes
/// their character knows, whether they have won and whether dark gates work for
/// them.
pub(super) fn gates(
    In(request): In<Option<Value>>,
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) -> BrpResult {
    let GatesParams {
        player,
        skip,
        learn,
        won,
    } = params(request)?;
    let client = connections
        .clients_mut()
        .get_mut(player)
        .ok_or_else(|| refused(format!("no player {player}")))?;
    let world = worlds.of(client.world);
    if let Some(ticks) = skip {
        world.dark_gates.skip(ticks);
    }
    if let Some(rune) = learn.iter().find(|&&rune| rune > 31) {
        return Err(refused(format!("no rune {rune}")));
    }
    if !learn.is_empty() {
        (learn.into_iter()).for_each(|rune| teach(&mut client.sheet.skills, rune));
        client.send_sheet(world.action_clock.ticks());
        client.send_endgame();
    }
    if let Some(won) = won {
        client.set_won(won);
    }
    let planet = GateAddress::for_world(world.seed, 0).map(GateAddress::seed);
    let relit = planet.and_then(|planet| world.dark_gates.last_relit(planet));
    let own = &client.endgame.saved;
    Ok(json!({
        "planet": planet.map(|planet| format!("{:?}", world.dark_gates.on_planet(planet))),
        "relit": relit.map(|relit| json!({ "entrance": relit.entrance, "round": relit.round })),
        "runes": client.known_runes().iter().collect::<Vec<u8>>(),
        "won": own.won,
        "past_dark_gates": client.past_dark_gates(),
    }))
}
