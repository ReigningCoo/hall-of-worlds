//! A player cooking (`Ability::Cook`, cooking plan PR 9), as Alchemy is run
//! (`alchemy.rs`): the client sends a `CookOrder` (`ClientMessage::Cook`),
//! kept here while each run winds up for its steps' times
//! (`cooking::run_ticks`). When a run lands the order is checked again
//! against what is carried and the kitchen (`cook_kitchen.rs`,
//! `Inventory::check_cooking`), the ingredients are used up (whole bottles
//! given back empty, vessels and casks drawn from, intermediates from what is
//! carried or the hearth's storage), fungi handled harm as picking them
//! would, the chance and luck are rolled from a fresh seed
//! (`cooking::outcome`), and each output is given as a Dish or an
//! intermediate (`food::food_item`) with the culture put in if one ferments
//! (it is used up then). Each step's sub-skill is practised either way; a lit
//! hearth leaves Ash for the heat used (`crafting_bench::hearth_ash`). Then
//! the next run begins, until `count` runs are done or the ingredients run
//! out. Moving or being harmed calls it off, repeats and all
//! (`stop_collecting`). A run that works is remembered in the recipe book as
//! an own recipe (`Inventory::cooking_recipe`, read before anything is used
//! up; named as its last output was classified).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::cooking::{CookOrder, run_ticks};
use shared::protocol::{Landed, ServerMessage};

use super::Client;
use super::action::Action;
use super::cook_run::cook_kitchen::{KitchenHere, Stand, kitchen_here};
use super::cook_run::{CookRan, check_cook, cook_run};
use crate::ServerWorld;
use crate::combat::{Act, Pending};

/// `ClientMessage::Cook`: the order kept for when it begins, and Cook asked
/// for like any ability, one at a time. Always stays.
pub(super) fn ask_cook(client: &mut Client, order: CookOrder) -> bool {
    if client.is_at(&Act::Cook) {
        return true;
    }
    client.cooking = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.queue(Action::UseAbility {
            ability: Ability::Cook,
            target: None,
        });
    }
    true
}

/// The kitchen and what one run of the kept order makes, or `None` if it
/// can't be run now.
fn checked(
    client: &Client,
    world: &mut ServerWorld,
    order: &CookOrder,
) -> Option<(KitchenHere, shared::cooking::Checked)> {
    let Ok(here) = kitchen_here(Stand::of(client), world, order) else {
        debug!("Not cooking: not at the hearth asked for");
        return None;
    };
    let checked = check_cook(client, order, &here)?;
    Some((here, checked))
}

/// Cook asked for with the order kept (`cooking`): a run begins if what is
/// carried and the kitchen allow it. Whether the client is still there, and
/// what it cost.
pub(super) fn start_cook(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.cooking.clone() else {
        return (true, 0);
    };
    if checked(client, world, &order).is_none() {
        client.cooking = None;
        return (true, 0);
    }
    let skills = shared::cooking::CookingSkills::of(&client.sheet.skills);
    let tick = world.action_clock.ticks();
    let lands_in = run_ticks(&order.steps, skills);
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Cook,
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Cook,
        target: None,
        lands_in: lands_in as u32,
        ready_in: lands_in as u32,
    });
    // As long as the wind-up, so the player acts again once it lands.
    let cost = (lands_in * u64::from(client.speed)).min(u64::from(u32::MAX)) as u32;
    (stayed, cost)
}

/// A run's wind-up is over: what it makes from what is still carried, or
/// nothing if that changed; the next run asked for if any are left. `false`
/// if the client has gone.
pub(super) fn land_cook(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.cooking.take() else {
        return true;
    };
    let Some((here, checked)) = checked(client, world, &order) else {
        return client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Fizzled,
        });
    };
    let CookRan { made, ash } = cook_run(client, world, (&order, &here, &checked), tick);
    order.count -= 1;
    let left = order.count;
    if left > 0 {
        ask_cook(client, order);
    }
    client.unsaved = true;
    client.update_speed(tick);
    client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Cooked { made, ash, left },
        })
}
