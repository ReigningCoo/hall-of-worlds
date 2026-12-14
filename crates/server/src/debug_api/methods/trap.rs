//! `server.trap`: a trap put beside a player as the generators would (traps
//! plan PR 7), known to them, with a safety if asked, for checking how
//! traps, safeties and the abilities look and work without finding one.

use bevy::prelude::*;
use serde::Deserialize;
use shared::dungeon::Cell;
use shared::furniture::Furniture;
use shared::item::Quality;
use shared::trap::{Device, Safety, SafetyKind, SetTrap, Setter, TrapAt, TrapPiece, TriggerItem};

use super::super::{BrpResult, Value, json, params, refused};
use crate::ids::new_id;
use crate::sites::traps::TrapPlace;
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
    let client = (connections.clients_mut().get_mut(p.player))
        .ok_or_else(|| refused(format!("no player {}", p.player)))?;
    let visit = (client.visit.as_ref()).ok_or_else(|| refused("not on a level".to_owned()))?;
    let (px, py) = visit.position();
    let (x, y) = (px + p.dx, py + p.dy);
    let (place, (cx, cy)) =
        (visit.trap_cell((x, y))).ok_or_else(|| refused("no traps kept there".to_owned()))?;
    let level = visit.cells();
    let chest = (level.furniture())
        .find(|f| matches!(f.furniture, Furniture::Chest { .. }) && f.cells().any(|c| c == (x, y)));
    let at = match (level.cell(x, y), chest) {
        (Cell::Door, _) => TrapAt::Door { x: cx, y: cy },
        (_, Some(_)) => TrapAt::Chest { x: cx, y: cy },
        _ => TrapAt::Cell { x: cx, y: cy },
    };
    let wall = (-2..=2_i64)
        .flat_map(|dy| (-2..=2_i64).map(move |dx| (dx, dy)))
        .map(|(dx, dy)| (x + dx, y + dy))
        .find(|&(wx, wy)| level.cell(wx, wy).is_wall());
    let wall = wall.map(|(wx, wy)| (cx + (wx - x) as i32, cy + (wy - y) as i32));
    let mut trap = SetTrap::new(new_id(), piece, at, Quality::Common, Setter::Site);
    trap.hidden = !p.seen;
    trap.safety = match p.safety.as_deref() {
        None => None,
        Some("lock") => Some(Safety::new(SafetyKind::Lock(new_id()), (cx, cy))),
        Some(kind) => {
            let kind = match kind {
                "lever" => SafetyKind::Lever,
                "hole" => SafetyKind::Hole,
                "heat" => SafetyKind::HeatCatch,
                _ => return Err(refused(format!("no safety {kind}"))),
            };
            let wall = wall.ok_or_else(|| refused("no wall within 2 cells".to_owned()))?;
            Some(Safety::new(kind, wall))
        }
    };
    let world = worlds.of(client.world);
    put(world, place, trap.clone());
    match (p.identified, trap.safety.is_some()) {
        (true, true) => client.detect_trap(place, &trap),
        (identified, _) => client.learn_trap(place, &trap, identified),
    };
    Ok(json!({ "id": trap.id.to_string(), "x": x, "y": y, "at": format!("{at:?}") }))
}

/// Puts `trap` on `place`.
fn put(world: &mut crate::ServerWorld, place: TrapPlace, trap: SetTrap) {
    let levels = &mut world.site_mut(place.site).levels;
    let level = levels.entry(place.index).or_default();
    level.traps.get_or_insert_default().push(trap);
}

/// A piece by its name, any case; "Spiked Pit" for a pit with spikes.
fn piece_named(name: &str) -> Option<TrapPiece> {
    if name.eq_ignore_ascii_case("spiked pit") {
        return Some(TrapPiece::Device(Device::Pit { spikes: true }));
    }
    let devices = Device::ALL.iter().map(|&d| TrapPiece::Device(d));
    let triggers = TriggerItem::ALL.iter().map(|&t| TrapPiece::Trigger(t));
    devices
        .chain(triggers)
        .find(|piece| piece.name().eq_ignore_ascii_case(name))
}
