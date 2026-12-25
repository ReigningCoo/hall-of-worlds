//! Doing what each client has queued, as far as its energy goes, each action
//! at the tick it was ready: a slow frame then takes every move its time
//! allowed, not one (the energy saved up is capped at a tick's worth, so
//! counting from the frame's own tick would lose the rest).

use bevy::prelude::*;
use shared::energy::CHANGE_MAP_COST;

use super::moves::{move_taken, step_taken};
use super::teleport;
use crate::connections::{self, Action, Client};
use crate::{ServerWorld, gates, ground, sites};

/// Does what a client has asked, as far as it has the energy, in order: each
/// action at the tick its energy was ready, from where the queue was left
/// waiting last frame (never before this frame if it was empty then, so
/// standing about saves nothing up). `false` if gone.
/// `size` is the most in a group (pets bought need room among them).
pub(in crate::connections) fn act(client: &mut Client, world: &mut ServerWorld, size: u8) -> bool {
    let now = world.action_clock.ticks();
    let mut tick = client
        .served_at
        .unwrap_or(now)
        .max(client.energy.since())
        .min(now);
    // Nothing more once going into or out of the inn (`sites::move_inn`).
    while client.inn.moving.is_none() {
        let ready = client.energy.ready_at(tick, client.speed);
        if ready > now {
            break;
        }
        let Some(action) = client.waiting.pop_front() else {
            break;
        };
        tick = ready;
        let map = client.map;
        let working = client.fight.pending.is_some();
        let (stayed, cost) = do_action(client, world, (action, size), tick);
        if !stayed {
            return false;
        }
        let cost = if client.map == map {
            cost
        } else {
            CHANGE_MAP_COST
        };
        // An ability begun can be called off, its time given back.
        if !working && client.fight.pending.is_some() {
            client.energy.work(tick, client.speed, cost);
        } else {
            client.energy.spend(tick, client.speed, cost);
        }
    }
    client.served_at = (!client.waiting.is_empty()).then_some(tick);
    // Walked or moved out of reach of a trade's shop: it closes.
    connections::trade::keep_in_reach(client, world)
}

/// Does one action at `tick`: whether the client is still there, and what it
/// cost.
fn do_action(
    client: &mut Client,
    world: &mut ServerWorld,
    (action, size): (Action, u8),
    tick: u64,
) -> (bool, u32) {
    let map = client.map;
    let from = client.standing();
    match action {
        Action::Step {
            number,
            count,
            step,
        } => {
            client.steps.dealt_with(number);
            let step = client.stumbled_step(count, step);
            let taken = step_taken(client, world, step);
            client.moved_from(from, map);
            client.walked_on(from, map, tick, taken)
        }
        Action::Move { number, count, to } => {
            client.steps.dealt_with(number);
            let taken = match client.stumbled_move(count, to) {
                Some(to) => move_taken(client, world, to),
                // Stumbled on the spot.
                None => (true, 0),
            };
            client.moved_from(from, map);
            client.walked_on(from, map, tick, taken)
        }
        Action::Teleport { number, to } => {
            client.steps.dealt_with(number);
            let taken = teleport::teleport_taken(client, world, to);
            client.moved_from(from, map);
            taken
        }
        Action::EnterSite { chunk } => (sites::enter_poi(client, world, chunk), 0),
        Action::EnterGate { entrance } => (gates::enter_gate(client, world, entrance), 0),
        Action::UseExit | Action::Down | Action::Up if client.sheet.vitals.fighting(tick) => {
            info!("Refused changing floors while fighting");
            (true, 0)
        }
        Action::UseExit => (sites::use_exit(client, world), 0),
        Action::Down => (sites::go_down(client, world), 0),
        Action::Up => (sites::go_up(client, world), 0),
        Action::OpenTrade { with } => (connections::trade::open(client, world, with), 0),
        Action::Trade(ask) => (connections::trade::answer(client, world, (ask, size)), 0),
        Action::Quest(shared::protocol::QuestAsk::Hire(hire)) => {
            (crate::companions::hire(client, world, hire, size), 0)
        }
        Action::Quest(shared::protocol::QuestAsk::Accept(id)) => {
            (crate::quests::accept_quest(client, world, id, size), 0)
        }
        Action::Quest(ask) => (crate::quests::answer_quest(client, world, ask), 0),
        Action::Ground(action) => ground::act(client, world, action),
        Action::Door(ask) => sites::door_act(client, world, ask),
        Action::Trap(ask) => sites::traps::answer_trap(client, world, ask),
        Action::Consume { item } => connections::consume::consume(client, world, item),
        Action::Pour { from, into } => connections::pour::pour(client, world, from, into),
        Action::FillLantern { lantern, bottle } => {
            connections::lantern::fill_lantern(client, world, lantern, bottle)
        }
        Action::Pick { x, y } => connections::pick_herb::start_pick(client, world, x, y),
        Action::Picking { x, y } => connections::pick_herb::pick_now(client, world, x, y),
        Action::Bench(ask) => connections::bench::bench_act(client, world, ask, None),
        Action::PutPart {
            bench,
            on_top,
            item,
            part,
        } => {
            let put = shared::protocol::BenchAsk::Put {
                bench,
                on_top,
                item,
            };
            connections::bench::bench_act(client, world, put, Some(part))
        }
        Action::Recipe(ask) => connections::recipe_book::answer(client, world, ask),
        Action::Scroll(ask) => connections::scroll::answer(client, world, ask),
        Action::Butcher { ask, now } => connections::butcher::act(client, world, ask, now),
        Action::Extinguish => connections::campfire::extinguish::start_out(client, world),
        Action::Relight => connections::combat::start_relight(client, world),
        Action::Astrolabe(ask) => (
            crate::dark_gates::choose_on_astrolabe(client, world, ask),
            0,
        ),
        // Nothing may harm anyone in The Way Inn.
        Action::UseAbility { ability, .. } if sites::refuses_harm(client, ability) => (true, 0),
        Action::UseAbility {
            ability: shared::ability::Ability::Tame,
            target,
        } => connections::tame::start_tame(client, world, target, size),
        Action::UseAbility { ability, target } => {
            connections::combat::start_ability(client, world, ability, target)
        }
    }
}

#[cfg(test)]
mod tests;
