//! `server.trap`: a trap put beside a player as the generators would (traps
//! plan PR 7), known to them, with a safety if asked, for checking how
//! traps, safeties and the abilities look and work without finding one; and
//! `server.traps` (PR 11): every trap on their level, known or not, with a
//! puzzle trap's parts (trap puzzles plan PR 3).

use bevy::prelude::*;
use serde::Deserialize;
use shared::protocol::DevSafety;
use shared::trap::{Device, TrapPiece, TriggerItem};

use super::super::{BrpResult, Value, json, params, refused};
use crate::sites::traps::{DevTrap, put_dev_trap, traps_on};
use crate::{Connections, ServerWorlds};

#[derive(Deserialize)]
pub(super) struct TrapParams {
    /// Which connected player, in `server.state`'s order.
    #[serde(default)]
    player: usize,
    /// The device or trigger, by name ("Snare", "Pit", "Spiked Pit"...).
    piece: String,
    /// Cells from the player, east and south.
    #[serde(default)]
    dx: i64,
    #[serde(default)]
    dy: i64,
    /// Whether the player knows its kind (else only that it is there).
    #[serde(default = "yes")]
    identified: bool,
    /// Not hidden: seen by all, as a sprung pit or caltrops.
    #[serde(default)]
    seen: bool,
    /// "lever", "hole", "heat" (on a wall within 2 cells) or "lock".
    safety: Option<String>,
}

fn yes() -> bool {
    true
}

/// `server.trap { "piece": "Snare", "dx": 1, "safety": "lever" }`: puts it
/// on the cell (a door's or chest's trap there), the player knowing it;
/// answers its id and where it is.
pub(super) fn trap(
    In(request): In<Option<Value>>,
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) -> BrpResult {
    let p: TrapParams = params(request)?;
    let piece = piece_named(&p.piece).ok_or_else(|| refused(format!("no piece {}", p.piece)))?;
    let safety = match p.safety.as_deref() {
        None => None,
        Some("lever") => Some(DevSafety::Lever),
        Some("hole") => Some(DevSafety::Hole),
        Some("heat") => Some(DevSafety::HeatCatch),
        Some("lock") => Some(DevSafety::Lock),
        Some(kind) => return Err(refused(format!("no safety {kind}"))),
    };
    let client = (connections.clients_mut().get_mut(p.player))
        .ok_or_else(|| refused(format!("no player {}", p.player)))?;
    let visit = (client.visit.as_ref()).ok_or_else(|| refused("not on a level".to_owned()))?;
    let (px, py) = visit.position();
    let (x, y) = (px + p.dx, py + p.dy);
    let order = DevTrap {
        piece,
        at: (x, y),
        identified: p.identified,
        seen: p.seen,
        safety,
    };
    let world = worlds.of(client.world);
    let (trap, _) = put_dev_trap(client, world, order).map_err(refused)?;
    let at = trap.at;
    Ok(json!({ "id": trap.id.to_string(), "x": x, "y": y, "at": format!("{at:?}") }))
}

#[derive(Deserialize)]
pub(super) struct TrapsParams {
    #[serde(default)]
    player: usize,
}

/// `server.traps`: every trap on the player's level (and its cutouts'
/// sites' in the wilderness), known to them or not: kind, cell on their
/// level, setter, whether hidden, spent, safe and known.
pub(super) fn traps(
    In(request): In<Option<Value>>,
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
) -> BrpResult {
    let p: TrapsParams = params(request)?;
    let client = (connections.clients_mut().get_mut(p.player))
        .ok_or_else(|| refused(format!("no player {}", p.player)))?;
    let visit = (client.visit.as_ref()).ok_or_else(|| refused("not on a level".to_owned()))?;
    let world = worlds.of(client.world);
    let mut found = Vec::new();
    for place in visit.trap_places() {
        for trap in traps_on(world, place) {
            found.push(json!({
                "id": trap.id.to_string(),
                "piece": trap.piece.name(),
                "cell": visit.visit_cell(place, trap.at.cell()),
                "at": format!("{:?}", trap.at),
                "setter": format!("{:?}", trap.setter),
                "hidden": trap.hidden,
                "spent": trap.spent,
                "safety": trap.safety.map(|s| format!("{:?}", s.kind)),
                "safe": format!("{:?}", trap.safe),
                "next": trap.links.next.len(),
                "known": client.knows_trap(place, trap),
                "parts": trap.puzzle.as_ref().map(super::puzzle::parts_json),
            }));
        }
    }
    Ok(json!({ "traps": found }))
}

/// A piece by its name, any case; "Spiked Pit" for a pit with spikes.
pub(super) fn piece_named(name: &str) -> Option<TrapPiece> {
    if name.eq_ignore_ascii_case("spiked pit") {
        return Some(TrapPiece::Device(Device::Pit { spikes: true }));
    }
    let devices = Device::ALL.iter().map(|&d| TrapPiece::Device(d));
    let triggers = TriggerItem::ALL.iter().map(|&t| TrapPiece::Trigger(t));
    devices
        .chain(triggers)
        .find(|piece| piece.name().eq_ignore_ascii_case(name))
}
