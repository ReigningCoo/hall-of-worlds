//! `server.roster`: which wild and monster kinds live on a planet
//! (`shared::mob::Roster`), for an open world or any planet seed.

use bevy::prelude::*;
use serde::Deserialize;
use shared::creature::CreatureKind;
use shared::mob::Roster;
use shared::world::WorldSeed;

use super::super::{BrpResult, Value, json, params};
use super::worlds::{WorldParams, chosen};
use crate::ServerWorlds;

#[derive(Deserialize)]
pub(super) struct RosterParams {
    /// Which open world, the home unless asked.
    #[serde(flatten)]
    world: WorldParams,
    /// A planet seed to work the roster out for instead of an open world, as
    /// a world with no secret has it (`WorldSecret`): a new saved world's differs.
    #[serde(default)]
    seed: Option<u64>,
}

/// `server.roster { "seed": 12345 }`: the planet's mask, how many kinds live
/// there (and the fewest allowed), and every kind with its bits and whether it
/// is there (kinds without bits live everywhere).
pub(super) fn roster(In(request): In<Option<Value>>, worlds: Res<ServerWorlds>) -> BrpResult {
    let RosterParams { world, seed } = params(request)?;
    let roster = match seed {
        Some(seed) => Roster::of_planet(WorldSeed::new(seed).pois(None)),
        None => chosen(&worlds, world)?.pois.roster(),
    };
    let kinds: Vec<Value> = CreatureKind::ALL
        .iter()
        .map(|&kind| {
            json!({
                "kind": format!("{kind:?}"),
                "bits": Roster::bits_of(kind),
                "lives": roster.has(kind),
            })
        })
        .collect();
    Ok(json!({
        "mask": format!("{:08x}", roster.0),
        "count": roster.count(),
        "fewest": Roster::fewest(),
        "kinds": kinds,
    }))
}
