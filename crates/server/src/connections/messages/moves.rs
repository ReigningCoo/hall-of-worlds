//! Taking a player's steps on the world map and moves on levels and in the
//! Hall: whether each is allowed, and what it costs.

use bevy::prelude::*;
use shared::clearance::crowd_per_mille;
use shared::energy::{paced_move, site_move_cost};
use shared::movement::{Gait, LevelWay, Step};
use shared::spot::{CELL_SPAN, Spot};

use super::training::{Walked, terrain_at};
use crate::connections::Client;
use crate::sites::{self, Visit};
use crate::{ServerWorld, hall, world_map};

/// Takes a world map step, if it is allowed: whether the client is still
/// there, and what it cost, which is nothing if it was refused. Steps
/// anywhere else are refused (`Position` puts the client right).
pub(super) fn step_taken(client: &mut Client, world: &mut ServerWorld, step: Step) -> (bool, u32) {
    if client.visit.is_some() || client.character.hall.is_some() {
        info!("Refused a world map step off the world map");
        return (true, 0);
    }
    let from = client.world_position();
    let stayed = world_map::stepped(client, world, step);
    if client.world_position() == from {
        return (stayed, 0);
    }
    // Where it led before any wrapping round the planet.
    let to = step.from(from);
    let conditions = world.conditions();
    let ends = (
        world.ground.elevation(from.0, from.1, conditions),
        world.ground.elevation(to.0, to.1, conditions),
    );
    let (moved, cost) = client.world_step(world, (from, to), ends);
    (stayed && moved, cost)
}

/// Takes a move to `to` (units, as the client counts them) on a level or in
/// the Hall, if it is allowed: whether the client is still there, and what it
/// cost, which is nothing if it was refused.
pub(super) fn move_taken(client: &mut Client, world: &mut ServerWorld, to: Spot) -> (bool, u32) {
    if client.visit.is_none() {
        let Some(from) = client.character.hall else {
            info!("Refused a move on the world map");
            return (true, 0);
        };
        let to = to.offset(client.hall_origin * CELL_SPAN, 0);
        let gait = Gait::of(&client.sheet.skills);
        let squeeze = hall::landing(from, to, gait, client.size())
            .map_or(1000, |landing| landing.squeeze_per_mille());
        if !hall::moved(client, world, to) {
            return (true, 0);
        }
        return (true, paced_move(site_move_cost(from, to), squeeze.into()));
    }
    let Some(visit) = &client.visit else {
        return (true, 0);
    };
    let from = visit.spot();
    let to_cell = to.cell();
    let place = visit.population();
    let wild = visit.is_wilderness();
    // Floating over holes and water under a Levitate.
    let gait = Gait::of_sheet(&client.sheet);
    let size = client.size();
    // Into an own room of the inn not bought: never (companions plan PR 6).
    if sites::inn::barred(client, to_cell) {
        return (sites::refused(client, to), 0);
    }
    let Some(landing) = visit.landing(to, gait, size) else {
        return (sites::refused(client, to), 0);
    };
    // Priced before it is taken, by the shared rule on the level's ground.
    let relief = world.populations.0.get(&place).and_then(|p| p.relief());
    let terrain = wild.then(|| terrain_at(world, to_cell)).flatten();
    let way = LevelWay {
        level: visit.cells(),
        relief,
        terrain,
        gait,
    };
    let walked = Walked::of(&way, from, to, landing.jumped());
    // Enemies are in the way; anyone else is squeezed past, slowly.
    let kind = client.inventory.creature;
    let character = client.character_id.as_ref();
    let others = match client.god_mode {
        true => Vec::new(),
        false => world.crowd_round(place, kind, character),
    };
    let Some(crowd) = crowd_per_mille(size, from, to, &others) else {
        info!("Refused a move into an enemy, to {to:?}");
        return (true, 0);
    };
    let squeeze = landing.squeeze_per_mille().max(crowd);
    let slower = |cost: u32| paced_move(cost, squeeze.into());
    // Through a trapped cell on the way (a jump goes over it).
    if !landing.jumped()
        && let Some(stayed) = sites::traps::stopped_on_the_way(client, world, to)
    {
        let (moved, cost) = client.level_move(world, walked, wild);
        return (stayed && moved, slower(cost));
    }
    // Turned first, so they see the way they are going.
    client.face_spot(to);
    let stayed =
        sites::moved(client, to) && sites::follow(client, world) && sites::follow_inn(client);
    let Some(now) = client.visit.as_ref().map(Visit::spot) else {
        // Through a World Gate: the map change is charged instead.
        return (stayed, 0);
    };
    if now == from {
        return (stayed, 0);
    }
    let (moved, cost) = client.level_move(world, walked, wild);
    // Into a trap's cell: it may go off (traps plan PR 4).
    if now.cell() != from.cell() {
        sites::traps::stepped(client, world);
    }
    (stayed && moved, slower(cost))
}
