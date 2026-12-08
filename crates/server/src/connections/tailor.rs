//! A player at tailoring (`Ability::Tailor`, tailoring plan PR 5), as
//! leatherwork is run (`leatherwork.rs`): the client sends a
//! `TailoringOrder` (`ClientMessage::Tailor`), kept here while each run
//! winds up (`tailoring::run_ticks`, a Spindle quicker at a Spinning
//! Wheel). When a run lands the order is checked again against what is
//! carried and the workshop (`tailor/shop.rs`, `Inventory::check_tailoring`):
//! a process takes its pieces and gives the fibre, thread or cloth made; a
//! making cuts its cloth, takes the thread and gives the item made and the
//! offcuts (`tailor/land.rs`). Each step's sub-skill is practised either
//! way. Then the next run begins, until `count` runs are done or what it
//! needs runs out. Moving or being harmed calls it off, repeats and all
//! (`stop_collecting`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::alchemy::CERTAIN;
use shared::protocol::{Landed, ServerMessage};
use shared::rng::Seed;
use shared::tailoring::{TAILOR_PRACTICE, TailorChecked, TailoringOrder, Tool, run_ticks};

use super::Client;
use super::action::Action;
use super::bench::{faced_bench, wear_tool};
use super::give::practise;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::ids::new_id;
use shop::{ShopHere, tailorshop_here};

// Split into files (`cargo xtask lint` keeps files small).
mod land;
mod shop;

/// `ClientMessage::Tailor`: the order kept for when it begins, and Tailor
/// asked for like any ability, one at a time. Always stays.
pub(super) fn ask_tailor(client: &mut Client, mut order: TailoringOrder) -> bool {
    order.count = order.count.max(1);
    client.tailoring = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.waiting.push_back(Action::UseAbility {
            ability: Ability::Tailor,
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
    order: &TailoringOrder,
) -> Option<(ShopHere, TailorChecked)> {
    let Ok(here) = tailorshop_here(client, world, order) else {
        debug!("Not at tailoring: not at the bench asked for");
        return None;
    };
    let skills = &client.sheet.skills;
    match (client.inventory).check_tailoring(order, &here.shop(), skills) {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not at tailoring: {why:?}");
            None
        }
    }
}

/// Tailor asked for with the order kept (`tailoring`): a run begins if what
/// is carried and the workshop allow it. Whether the client is still there,
/// and what it cost.
pub(super) fn start_tailor(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.tailoring.clone() else {
        return (true, 0);
    };
    let Some((here, checked)) = checked(client, world, &order) else {
        client.tailoring = None;
        return (true, 0);
    };
    let tick = world.action_clock.ticks();
    let wheel = here.shop().wheel();
    let lands_in = run_ticks(checked.steps(), &client.sheet.skills, wheel);
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Tailor,
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Tailor,
        target: None,
        lands_in: lands_in as u32,
        ready_in: lands_in as u32,
    });
    // As long as the wind-up, so the player acts again once it lands.
    let cost = (lands_in * u64::from(client.speed)).min(u64::from(u32::MAX)) as u32;
    (stayed, cost)
}

/// Tells the client a run made nothing because what it needs changed.
fn fizzled(client: &mut Client) -> bool {
    client.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: None,
        landed: Landed::Fizzled,
    })
}

/// A run's wind-up is over: what it makes from what is still carried, or
/// nothing if that changed; the next run asked for if any are left.
/// `false` if the client has gone.
pub(super) fn land_tailor(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.tailoring.take() else {
        return true;
    };
    let Some((_, checked)) = checked(client, world, &order) else {
        return fizzled(client);
    };
    let mut rng = Seed::new(new_id().seed().value()).rng();
    let rolls = (
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
    );
    let made = match &checked {
        TailorChecked::Process(checked) => land::land_process(client, world, checked, rolls),
        TailorChecked::Make(checked) => match land::land_make(client, world, checked, rolls) {
            Some(made) => made,
            None => return fizzled(client),
        },
    };
    for step in checked.steps() {
        practise(client, step.tool.sub_skill(), TAILOR_PRACTICE, tick);
        let (bench, tool) = (faced_bench(client, order.bench), step.tool);
        wear_tool(client, world, bench, |item| {
            Tool::of_item(item) == Some(tool)
        });
    }
    order.count -= 1;
    let left = order.count;
    if left > 0 {
        ask_tailor(client, order);
    }
    client.unsaved = true;
    client.update_speed(tick);
    client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Tailor { made, left },
        })
}
