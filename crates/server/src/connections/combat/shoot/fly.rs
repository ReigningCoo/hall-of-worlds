//! Shots in flight, once every client has had its turn: each newly loosed
//! one told to the level, then every one flown on a stretch a tick
//! (`Flight::meets`), stopping on the first creature in its way (the shooter
//! never), or at its flight's end (`stop.rs`); one coming back meets nobody
//! and arrives in its thrower's hands (`back.rs`). They fly on whether or not
//! the shooter is still there. Holds are kept up after them (`hold.rs`).

use shared::combat::Body;
use shared::id::Id;
use shared::protocol::{ServerMessage, ShotNews};
use shared::world::WorldId;

use super::Way;
use super::back::arrive;
use super::hold::keep_holds;
use super::stop::{at_end, on_creature};
use crate::connections::Client;
use crate::storage::SiteId;
use crate::{ServerWorld, ServerWorlds, TICKS_PER_SECOND};

/// Everyone a shot may meet on its level: `ids[i]` is `bodies[i]`'s, and
/// which are players, by their place in `clients`.
pub(super) struct Present {
    pub ids: Vec<Id>,
    pub bodies: Vec<Body>,
    pub players: Vec<Option<usize>>,
}

/// Flies every client's shots on, and keeps up their holds.
pub(in crate::connections) fn fly_shots(clients: &mut [Client], worlds: &mut ServerWorlds) {
    for i in 0..clients.len() {
        let shooting = &clients[i].shooting;
        let mut on: Vec<Option<WorldId>> = Vec::new();
        let worlds_on = (shooting.flying.iter().map(|shot| shot.world))
            .chain(shooting.holds.iter().map(|hold| hold.shot.world));
        for world in worlds_on {
            if !on.contains(&world) {
                on.push(world);
            }
        }
        for world in on {
            fly_due(clients, i, worlds.of(world), world);
            keep_holds(clients, i, worlds.of(world), world);
        }
    }
}

/// Flies client `i`'s shots on `world` (whose id is `on`) to where they are
/// now, stopping those that meet someone or reach their end.
pub(in crate::connections) fn fly_due(
    clients: &mut [Client],
    i: usize,
    world: &mut ServerWorld,
    on: Option<WorldId>,
) {
    let tick = world.action_clock.ticks();
    let mut flying = std::mem::take(&mut clients[i].shooting.flying);
    flying.retain_mut(|shot| {
        if shot.world != on {
            return true;
        }
        let present = present(clients, world, on, shot.place);
        if !shot.told {
            let news = ShotNews::Flying {
                id: shot.id,
                flight: shot.flight,
                item: Box::new(shot.item.clone()),
            };
            tell(clients, &present, &ServerMessage::Shot(news));
            shot.told = true;
            return true;
        }
        let millis = tick.saturating_sub(shot.launched) * 1000 / TICKS_PER_SECOND as u64;
        let along = shot.flight.along_after(millis);
        if shot.way == Way::Back {
            if along < shot.flight.length {
                shot.along = along;
                return true;
            }
            arrive(clients, i, world, shot, &present);
            return false;
        }
        let except = present.ids.iter().position(|id| *id == shot.id.shooter);
        let met = (shot.flight).meets((shot.along, along), &present.bodies, except);
        match met {
            Some((along, index)) => {
                on_creature(clients, i, world, (shot, &present), (along, index))
            }
            None if along >= shot.flight.length => at_end(clients, i, world, shot, &present),
            None => {
                shot.along = along;
                true
            }
        }
    });
    flying.append(&mut clients[i].shooting.flying);
    clients[i].shooting.flying = flying;
}

/// Everyone on `place` in world `on`: its players, then its mobs.
pub(super) fn present(
    clients: &[Client],
    world: &ServerWorld,
    on: Option<WorldId>,
    place: (SiteId, u32),
) -> Present {
    let mut present = Present {
        ids: Vec::new(),
        bodies: Vec::new(),
        players: Vec::new(),
    };
    for (index, client) in clients.iter().enumerate() {
        let here = !client.gone
            && client.world == on
            && client.visit.as_ref().map(|visit| visit.population()) == Some(place);
        let Some(body) = client.body(world).filter(|_| here) else {
            continue;
        };
        present.ids.push(client.entity_id());
        present.bodies.push(body);
        present.players.push(Some(index));
    }
    if let Some(population) = world.populations.0.get(&place) {
        for mob in &population.mobs {
            present.ids.push(mob.id);
            present
                .bodies
                .push(Body::on(population.relief(), mob.spot, mob.size()));
            present.players.push(None);
        }
    }
    present
}

/// Tells every player on the level.
pub(super) fn tell(clients: &mut [Client], present: &Present, message: &ServerMessage) {
    for player in present.players.iter().flatten() {
        clients[*player].link.send(message);
    }
}
