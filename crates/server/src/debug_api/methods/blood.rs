//! `server.blood`: blood spilled at a player, and the spots on their level
//! (combat feedback plan PR 4), for checking how spots look and merge without
//! a fight.

use bevy::prelude::*;
use serde::Deserialize;
use shared::vitals::Points;

use super::super::{BrpResult, Value, json, params, refused};
use crate::{Connections, ServerWorlds};

#[derive(Deserialize)]
pub(super) struct BloodParams {
    /// Which connected player, in `server.state`'s order.
    #[serde(default)]
    player: usize,
    /// Points of harm to spill (none: only answers).
    harm: Option<u32>,
    /// How far from the player, in units (240 a cell), east and south.
    #[serde(default)]
    dx: i64,
    #[serde(default)]
    dy: i64,
}

/// `server.blood { "harm": 5, "dx": 240 }`: spills that much blood beside the
/// player on their level, then answers the spots there (place, radius, ticks
/// left).
pub(super) fn blood(
    In(request): In<Option<Value>>,
    connections: Res<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) -> BrpResult {
    let BloodParams {
        player,
        harm,
        dx,
        dy,
    } = params(request)?;
    let client = (connections.clients().get(player))
        .ok_or_else(|| refused(format!("no player {player}")))?;
    let visit = (client.visit.as_ref()).ok_or_else(|| refused("not on a level".to_owned()))?;
    let level = (visit.id(), visit.index());
    let at = visit.spot().offset(dx, dy);
    let world = worlds.of(client.world);
    let now = world.action_clock.ticks();
    if let Some(harm) = harm {
        world.blood.spill(level, at, Points::whole(harm), now);
    }
    let spots: Vec<Value> = (world.blood.spots_on(level).iter())
        .map(|spot| {
            json!({ "x": spot.at.x, "y": spot.at.y, "size": spot.size, "left": spot.left(now) })
        })
        .collect();
    Ok(json!({ "spots": spots }))
}
