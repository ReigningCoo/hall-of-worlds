//! Putting things on furniture with places and taking them off
//! (`ClientMessage::Bench`, crafting benches plan PR 2; any piece with places
//! since the tavern furniture plan PR 1), in turn with steps: the piece must
//! be in reach (`sites::HeldHere::in_reach`). Anyone may put or take
//! (owner's): tools on a bench, food in a Range's storage (cooking plan PR 8),
//! where its clocks run on real time at the land's warmth as on the ground,
//! casks on a rack of their size, bottles on a wine or spirit rack (one off
//! a stack), whose clocks go by world time as on the ground. A tool of a kind already there swaps with it; anything the piece
//! won't take is refused with `BenchRefused`, never saying why.

use bevy::prelude::*;
use shared::furniture::Furniture;
use shared::id::Id;
use shared::protocol::{BenchAsk, BenchNews, ServerMessage};
use shared::trap::Mount;
use shared::tutorial::Deed;

use super::Client;
use super::give::give;
use crate::ServerWorld;
use crate::ground::StackPart;
use crate::sites::{HeldHere, keep_held, settle_held};

// Tools wearing with use (durability plan PR 4), the bench's or carried.
mod repair;
mod tool_wear;
pub(super) use repair::{land_repair, start_repair};
pub(crate) use tool_wear::wear_tool;

/// Real time now, in Unix seconds, as food on the ground rests by.
fn unix_now() -> u64 {
    crate::quests::unix_now().max(0) as u64
}

/// Does what was asked of the bench, `part` being the part of a stack put on
/// it, if it is one. Whether the client is still there, and what it cost
/// (putting something on, as putting it down does).
pub(super) fn bench_act(
    client: &mut Client,
    world: &mut ServerWorld,
    ask: BenchAsk,
    part: Option<StackPart>,
) -> (bool, u32) {
    if let BenchAsk::Own(ask) = ask {
        return (crate::sites::inn::own_furniture(client, world, ask), 0);
    }
    if let BenchAsk::Vat(ask) = ask {
        return (super::leatherwork::answer_vat(client, world, ask), 0);
    }
    let (BenchAsk::Put { bench, .. } | BenchAsk::Take { bench, .. } | BenchAsk::Pour { bench, .. }) =
        ask
    else {
        return (true, 0);
    };
    let Some(visit) = &client.visit else {
        return (client.send_inventory(), 0);
    };
    let Some(here) = visit.held_at(bench.0, bench.1) else {
        debug!("No furniture with places at {bench:?}");
        return (client.send_inventory(), 0);
    };
    if visit.id().is_inn() && shared::inn::look_only(visit.index(), &here.piece) {
        debug!("The furniture with places at {bench:?} is only to look at");
        return (client.send_inventory(), 0);
    }
    if !here.in_reach(visit.spot()) {
        debug!("The furniture with places at {bench:?} is out of reach");
        return (client.send_inventory(), 0);
    }
    // Opening a chest sets off its traps (traps plan PR 4).
    let own = visit.own_room_at(bench.0, bench.1).is_some();
    let chest = matches!(here.piece.furniture, Furniture::Chest { .. });
    let (x, y) = here.piece.at;
    let pour = matches!(ask, BenchAsk::Pour { .. });
    if chest && !pour && !crate::sites::traps::opened(client, world, (x, y), Mount::Chest) {
        return (true, 0);
    }
    let put_on = match ask {
        BenchAsk::Pour { from, into, .. } => {
            let cost = super::bar_pour::pour_at_bar(client, world, here, (from, into));
            return (client.send_inventory(), cost);
        }
        BenchAsk::Put { item, .. } => put(client, world, here, (item, part)),
        BenchAsk::Dev(_) | BenchAsk::Own(_) | BenchAsk::Vat(_) => Some(0),
        BenchAsk::Take { item, .. } => {
            // From the chest in their own room at the inn: Garrick's Room quest.
            if take(client, world, here, item) && own && chest {
                crate::quests::tutorial::deed(client, Deed::TookFromChest);
            }
            Some(0)
        }
    };
    let stayed = put_on.is_some() || client.link.send(&ServerMessage::Bench(BenchNews::Refused));
    (stayed && client.send_inventory(), put_on.unwrap_or(0))
}

/// Puts carried `item` (or this part of its stack) on the piece, giving back what it swaps with. What it
/// cost, or `None` if the piece refused it; something that can't be let go of
/// isn't refused, only left where it is, for nothing.
fn put(
    client: &mut Client,
    world: &mut ServerWorld,
    here: HeldHere,
    (item, part): (Id, Option<StackPart>),
) -> Option<u32> {
    // No such part: left where it is.
    let Some(item) = super::stack_parts::lift_now(client, item, part) else {
        return Some(0);
    };
    // Of a stack (bottles), only one goes, one to a place; a log basket's
    // place takes a stack of kindling, up to as many as it holds.
    let per_place = here.holder.per_place();
    let stacked = client
        .inventory
        .find(item)
        .is_some_and(|found| found.count() > per_place);
    let item = match stacked {
        true => match client
            .inventory
            .lift_count(item, per_place, &mut crate::ids::new_id)
        {
            Some(one) => one,
            None => return Some(0),
        },
        false => item,
    };
    let Some(found) = client.inventory.find(item) else {
        return Some(0);
    };
    let celsius = world.habitat_at(client.world_position()).celsius;
    let mut tools = settle_held(world, here.key, here.holder, celsius);
    if tools.clone().put(found.clone()).is_err() {
        return None;
    }
    let tick = world.action_clock.ticks();
    let letting_go = |after: &mut shared::item::Inventory| drop(after.hand_over(item));
    if !client.may_take_off(item) || !client.change_allowed(letting_go, tick) {
        return Some(0);
    }
    let cost = client.inventory.put_down_cost(item);
    let Some(mut item) = client.inventory.hand_over(item) else {
        return Some(0);
    };
    // Food left in storage rests as on the ground, casks and sealed bottles
    // on a rack go by world time (tools have no clocks).
    let now = unix_now();
    item.lay_food_down(now);
    item.lay_decay_down(now);
    item.lay_casks_down(now);
    let Ok(old) = tools.put(item) else {
        unreachable!("checked on a copy");
    };
    if let Some(old) = old {
        give(client, world, old);
    }
    keep_held(world, here.key, tools);
    client.unsaved = true;
    client.update_speed(tick);
    Some(cost)
}

/// Takes `item` off the piece into what is carried (or onto the ground).
/// Whether it was there to take.
fn take(client: &mut Client, world: &mut ServerWorld, here: HeldHere, item: Id) -> bool {
    let celsius = world.habitat_at(client.world_position()).celsius;
    let mut tools = settle_held(world, here.key, here.holder, celsius);
    let Some(mut tool) = tools.take(item) else {
        return false;
    };
    // Stored food's and racked casks' time lying there counted (a cask's last
    // seconds as on the ground), their clocks carried from now.
    let now = unix_now();
    tool.rest_food(0, now, celsius);
    tool.decay(0, now, celsius);
    let _ = tool.age_casks(0, now);
    keep_held(world, here.key, tools);
    give(client, world, tool);
    client.unsaved = true;
    client.update_speed(world.action_clock.ticks());
    true
}
