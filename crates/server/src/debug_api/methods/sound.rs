//! `server.sound` (sound effects plan PR 3): a sound by key made near a
//! player (`entities::make_sound`), told to whoever hears it but can't see it.

use bevy::prelude::*;
use serde::Deserialize;

use super::super::{BrpResult, Value, json, params, refused};
use crate::{Connections, ServerWorlds};

#[derive(Deserialize)]
pub(super) struct SoundParams {
    #[serde(default)]
    player: usize,
    key: String,
    #[serde(default)]
    dx: i64,
    #[serde(default)]
    dy: i64,
    /// How far it carries for normal hearing, in cells.
    #[serde(default = "eight")]
    cells: u32,
}

fn eight() -> u32 {
    8
}

/// `server.sound {player?, key, dx?, dy?, cells?}`: a sound by `key` made
/// `dx`, `dy` cells from the player, carrying `cells` (8 at first).
pub(super) fn sound(
    In(request): In<Option<Value>>,
    connections: Res<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) -> BrpResult {
    let p: SoundParams = params(request)?;
    let client = (connections.clients().get(p.player))
        .ok_or_else(|| refused(format!("no player {}", p.player)))?;
    let visit = (client.visit.as_ref()).ok_or_else(|| refused("not on a level".to_owned()))?;
    let at = visit.spot().offset(p.dx * 240, p.dy * 240);
    let place = visit.population();
    let world = worlds.of(client.world);
    let made = crate::entities::heard::make_sound(world, place, &p.key, at, p.cells);
    Ok(json!({ "made": made, "at": format!("{at:?}") }))
}
