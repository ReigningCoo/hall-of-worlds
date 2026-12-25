//! Going into the wilderness by a guarded gate arrives a way off it, out of
//! sight of its guards: never among them, so that sneaking past them starts
//! from outside (endgame).

use shared::dark_gate::{ARRIVE_FROM_GATE, PlanetGates};
use shared::hall::GateAddress;
use shared::pathfinding::DistanceMap;

use super::explore::nearest_walkable;
use super::window::window;
use crate::ServerWorld;

/// Where arriving at `at` puts a player: there, unless that is nearer the
/// planet's guarded gate than `ARRIVE_FROM_GATE`; then on ground they can walk to
/// it from, that far off if the land goes that far (a small island may not),
/// the southernmost of it.
pub(super) fn off_guarded_gate(world: &mut ServerWorld, at: (i64, i64)) -> (i64, i64) {
    let Some(gate) = guarded_gate(world) else {
        return at;
    };
    let width = world.wilderness.wild.width();
    let across = (at.0 - gate.0).rem_euclid(width);
    let apart = across.min(width - across).max((at.1 - gate.1).abs());
    if apart >= ARRIVE_FROM_GATE {
        return at;
    }
    let level = window(world, gate).level.level;
    let ways = DistanceMap::to(&level, nearest_walkable(&level, gate));
    let reach = -ARRIVE_FROM_GATE..=ARRIVE_FROM_GATE;
    let cells = (reach.clone()).flat_map(|dy| reach.clone().map(move |dx| (dx, dy)));
    cells
        .filter(|&(dx, dy)| ways.cost((gate.0 + dx, gate.1 + dy)).is_some())
        .max_by_key(|&(dx, dy)| (dx.abs().max(dy.abs()), dy, -dx.abs(), dx))
        .map_or(at, |(dx, dy)| (gate.0 + dx, gate.1 + dy))
}

/// The cell of the planet's gate that is dark or on its way back, as its guards
/// stay until it is restored, if it stands.
fn guarded_gate(world: &ServerWorld) -> Option<(i64, i64)> {
    let planet = GateAddress::for_world(world.seed, 0)?.seed();
    let (PlanetGates::Dark(entrance) | PlanetGates::Recovering { entrance, .. }) =
        world.dark_gates.on_planet(planet)
    else {
        return None;
    };
    let (x, y) = world.gate_position(entrance)?;
    Some(world.wilderness.wild.centre_of(x, y))
}
