//! `server.inn_exit`: where a player in The Way Inn comes out into the Hall,
//! by the gate their Astrolabe is set to: read, set or rerolled, to test
//! leaving as a new character does (`sites::inn::first_exit`;
//! `HOW_DEBUG_INN_EXIT` sets it for every new character).

use bevy::prelude::*;
use serde::Deserialize;
use shared::hall::{GatePlace, gate_across};
use shared::rng::Seed;

use super::super::{BrpResult, Value, json, params, refused};
use crate::Connections;
use crate::sites::inn::first_exit::{rolled, tile_from};

#[derive(Deserialize)]
pub(super) struct InnExitParams {
    /// Which connected player, in `server.state`'s order.
    #[serde(default)]
    player: usize,
    /// The gate itself, by its number along the Hall.
    gate: Option<u32>,
    /// A Hall tile to come out by, `"x"` or `"x,y"` as the variable takes it.
    set: Option<String>,
    /// Somewhere else along the walkway, rolled from this (any number).
    reroll: Option<u64>,
}

/// `server.inn_exit { "player": 0, "set": "1000,1" }` `{ "reroll": 7 }`
/// or `{ "gate": 12 }`: the gate a player in the inn has their Astrolabe set to,
/// and the Hall tile opposite it that they come out on, after setting it to the
/// gate across from a tile or to a gate.
pub(super) fn inn_exit(
    In(request): In<Option<Value>>,
    mut connections: ResMut<Connections>,
) -> BrpResult {
    let InnExitParams {
        player,
        gate,
        set,
        reroll,
    } = params(request)?;
    let client = connections
        .clients_mut()
        .get_mut(player)
        .ok_or_else(|| refused(format!("no player {player}")))?;
    if !crate::sites::in_inn(client) {
        return Err(refused("not in the inn".to_string()));
    }
    let tile = match (set, reroll) {
        (Some(text), _) => {
            Some(tile_from(&text).ok_or_else(|| refused(format!("not a Hall tile: {text}")))?)
        }
        (None, Some(seed)) => Some(rolled(Seed::new(seed).derive("inn exit reroll"))),
        (None, None) => None,
    };
    let gate = gate.map(GatePlace::from_number);
    if let Some(gate) = gate.or(tile.map(|(x, y)| gate_across(x, y))) {
        client.set_astrolabe(gate);
    }
    let (x, y) = client.inn_exit().cell();
    Ok(json!({
        "character": client.character_id,
        "gate": client.astrolabe().number(),
        "exit": { "x": x, "y": y },
    }))
}
