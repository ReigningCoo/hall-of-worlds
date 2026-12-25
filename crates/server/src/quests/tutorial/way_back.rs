//! The way back to Garrick from a planet while the story's quest is under way
//! (`InnNews::WayBack`): the nearest gate the player can go through. In the
//! Hall they are shown nothing, as the way into the inn is theirs to notice
//! (owner).

use shared::hall::GateAddress;
use shared::world_gate::WORLD_GATES;

use crate::ServerWorld;
use crate::connections::Client;

/// The nearest gate that isn't dark for the player: a point on the world map,
/// or in the wilderness its cell, counted the near way round from theirs.
pub(super) fn way_back(client: &Client, world: &ServerWorld) -> Option<(i64, i64)> {
    client.inn.tutorial.saved.book.story?;
    let on_map = match (&client.visit, client.character.hall) {
        (Some(visit), _) if visit.is_wilderness() => false,
        (None, None) => true,
        _ => return None,
    };
    let (x, y) = client.world_position();
    let across =
        |to: i64, from: i64, width: i64| (to - from + width / 2).rem_euclid(width) - width / 2;
    let gates = (0..WORLD_GATES as u8).filter_map(|entrance| {
        let address = GateAddress::for_world(world.seed, entrance)?;
        let open = client.can_cross(&world.dark_gates, address);
        world.gate_position(entrance).filter(|_| open)
    });
    let gate = gates.min_by_key(|gate| {
        let (dx, dy) = (across(gate.0, x, world.width), gate.1 - y);
        dx * dx + dy * dy
    })?;
    if on_map {
        return Some(gate);
    }
    let wild = &world.wilderness.wild;
    let (cell_x, cell_y) = wild.centre_of(gate.0, gate.1);
    let from = client.visit.as_ref()?.position().0;
    Some((from + across(cell_x, from, wild.width()), cell_y))
}
