//! Whether a player has a dark gate in sight, by the server's own view of
//! what they see: that is what sends them to ask Garrick about it (owner).

use shared::dark_gate::GateState;
use shared::hall::{GatePlace, wrap_x};
use shared::protocol::BrokenGate;

use crate::ServerWorld;
use crate::connections::Client;

/// How near, in tiles of the Hall, a gate is plainly dark and burnt rather
/// than one of many along it (Claude's guess).
const PLAIN_IN_HALL: i64 = 16;

/// The same on the world map, in its points.
const PLAIN_ON_MAP: i64 = 40;

/// Whether one of the broken gates `near` the player is dark to them and
/// plainly in sight: ahead of them in the Hall, seen in the wilderness, or
/// close by on the world map. A recovering gate isn't dark, nor is any to
/// someone who can go through it.
pub(super) fn sees_dark(client: &mut Client, world: &ServerWorld, near: &[BrokenGate]) -> bool {
    let dark = (near.iter()).filter(|gate| gate.state == GateState::Dark && !gate.open);
    let mut dark = dark.map(|gate| GatePlace::from_number(gate.place));
    if client.visit.is_none()
        && let Some(at) = client.character.hall
    {
        let cone = client.cone();
        return dark.any(|gate| {
            let along = nearest(gate.x(), wrap_x(at.cell().0), shared::hall::HALL_LENGTH);
            let cell = (at.cell().0 + along, gate.y());
            along.abs() <= PLAIN_IN_HALL && cone.is_none_or(|cone| cone.sees_cell(cell))
        });
    }
    // On a planet: its own one.
    let Some((x, y)) = dark.find_map(|gate| world.gate_position(gate.address().entrance())) else {
        return false;
    };
    if client.visit.is_none() {
        let (from_x, from_y) = client.world_position();
        let across = nearest(x, from_x, world.width).abs();
        return across.max((y - from_y).abs()) <= PLAIN_ON_MAP;
    }
    let wild = &world.wilderness.wild;
    let (cell_x, cell_y) = wild.centre_of(x, y);
    let cone = client.cone();
    let Some(visit) = client.visit.as_mut().filter(|visit| visit.is_wilderness()) else {
        return false;
    };
    let from = visit.position().0;
    let cell = (from + nearest(cell_x, from, wild.width()), cell_y);
    cone.is_none_or(|cone| cone.sees_cell(cell)) && visit.can_see(cell.0, cell.1)
}

/// How far `to` is from `from`, the near way round a map this wide.
fn nearest(to: i64, from: i64, width: i64) -> i64 {
    (to - from + width / 2).rem_euclid(width) - width / 2
}
