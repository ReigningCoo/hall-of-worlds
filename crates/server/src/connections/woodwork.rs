//! A player woodworking (`Ability::Woodwork`, woodwork plan PR 3), as
//! cooking is run (`cook.rs`): the client sends a `WoodworkOrder`
//! (`ClientMessage::Woodwork`), kept here while each run winds up for its
//! steps' times (`woodwork::run_ticks`). When a run lands the order is
//! checked again against what is carried and the workshop
//! (`woodwork/shop.rs`, `Inventory::check_woodwork`): a processing step
//! turns a log, stave or billet, carried or lying in reach, into pieces of
//! wood stock and kindling; a making takes each part's grams and its waste
//! (`woodwork::part_uses`, the rest of a piece kept), its finish's bottle
//! (given back empty), rolls the chance and luck from a fresh seed
//! (`woodwork::rolled`) and gives the item and the offcuts as kindling.
//! Each step's sub-skill is practised either way. Then the next run
//! begins, until `count` runs are done or what it needs runs out. Moving
//! or being harmed calls it off, repeats and all (`stop_collecting`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::alchemy::CERTAIN;
use shared::item::Item;
use shared::protocol::{Landed, ServerMessage, Woodworked};
use shared::rng::Seed;
use shared::woodwork::{Tool, WOOD_PRACTICE, WoodChecked, WoodworkOrder, process, run_ticks};

use super::Client;
use super::action::Action;
use super::bench::{faced_bench, wear_tool};
use super::give::{give, practise};
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::ids::new_id;
use make::land_make;
use shop::{ShopHere, workshop_here};
use take::take_piece;

// Split into files (`cargo xtask lint` keeps files small).
mod make;
mod shop;
mod take;

/// `ClientMessage::Woodwork`: the order kept for when it begins, and
/// Woodwork asked for like any ability, one at a time. Always stays.
pub(super) fn ask_woodwork(client: &mut Client, mut order: WoodworkOrder) -> bool {
    order.count = order.count.max(1);
    client.woodwork = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.waiting.push_back(Action::UseAbility {
            ability: Ability::Woodwork,
            target: None,
        });
    }
    true
}

/// The workshop and one run of the kept order checked, or `None` if it
/// can't be run now.
fn checked(
    client: &Client,
    world: &mut ServerWorld,
    order: &WoodworkOrder,
) -> Option<(ShopHere, WoodChecked)> {
    let Ok(here) = workshop_here(client, world, order) else {
        debug!("Not woodworking: not at the Workbench asked for");
        return None;
    };
    let checked = (client.inventory).check_woodwork(order, &here.workshop(), &client.sheet.skills);
    match checked {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not woodworking: {why:?}");
            None
        }
    }
}

/// Woodwork asked for with the order kept (`woodwork`): a run begins if
/// what is carried and the workshop allow it. Whether the client is still
/// there, and what it cost.
pub(super) fn start_woodwork(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.woodwork.clone() else {
        return (true, 0);
    };
    if checked(client, world, &order).is_none() {
        client.woodwork = None;
        return (true, 0);
    }
    let tick = world.action_clock.ticks();
    let lands_in = run_ticks(&order, &client.sheet.skills);
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Woodwork,
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Woodwork,
        target: None,
        lands_in: lands_in as u32,
        ready_in: lands_in as u32,
    });
    // As long as the wind-up, so the player acts again once it lands.
    let cost = (lands_in * u64::from(client.speed)).min(u64::from(u32::MAX)) as u32;
    (stayed, cost)
}

/// A run's wind-up is over: what it makes from what is still carried, or
/// nothing if that changed; the next run asked for if any are left.
/// `false` if the client has gone.
pub(super) fn land_woodwork(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.woodwork.take() else {
        return true;
    };
    let fizzled = |client: &mut Client| {
        client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Fizzled,
        })
    };
    let Some((here, checked)) = checked(client, world, &order) else {
        return fizzled(client);
    };
    let made = match checked {
        WoodChecked::Process(checked) => {
            let made_at = Some(world.made_now());
            let Some(input) = take_piece(client, world, checked.input.id) else {
                return fizzled(client);
            };
            let done = process(
                checked.processing,
                &input,
                checked.root,
                here.today,
                made_at,
                &mut new_id,
            );
            let Some(done) = done else {
                give(client, world, input);
                return fizzled(client);
            };
            let made = Woodworked::Processed {
                blank: checked.processing.makes(),
                pieces: done.pieces.len() as u32,
                kindling: done.kindling.as_ref().map_or(0, Item::count),
            };
            for piece in done.pieces.into_iter().chain(done.kindling) {
                give(client, world, piece);
            }
            practise(client, checked.step.tool.sub_skill(), WOOD_PRACTICE, tick);
            wear(client, world, &order, checked.step.tool);
            made
        }
        WoodChecked::Make(checked) => {
            let mut rng = Seed::new(new_id().seed().value()).rng();
            let chance_roll = rng.range_u64(0, u64::from(CERTAIN)) as u32;
            let luck_roll = rng.range_u64(0, u64::from(CERTAIN)) as u32;
            let Some(made) = land_make(client, world, &checked, (chance_roll, luck_roll)) else {
                return fizzled(client);
            };
            for step in &checked.steps {
                practise(client, step.tool.sub_skill(), WOOD_PRACTICE, tick);
                wear(client, world, &order, step.tool);
            }
            made
        }
    };
    order.count -= 1;
    let left = order.count;
    if left > 0 {
        ask_woodwork(client, order);
    }
    client.unsaved = true;
    client.update_speed(tick);
    client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Woodwork { made, left },
        })
}

/// Wears the tool a step used (`tool_wear`): the Workbench's, else carried.
fn wear(client: &mut Client, world: &mut ServerWorld, order: &WoodworkOrder, tool: Tool) {
    let bench = faced_bench(client, order.bench);
    wear_tool(client, world, bench, |item| {
        Tool::of_item(item) == Some(tool)
    });
}
