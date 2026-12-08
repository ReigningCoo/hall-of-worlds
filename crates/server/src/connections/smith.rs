//! A player smithing (`Ability::Smith`, smithing plan PR 3), as woodworking
//! is run (`woodwork.rs`): the client sends a `SmithingOrder`
//! (`ClientMessage::Smith`), kept here while each run winds up for its
//! steps' times (`SmithChecked::seconds`). When a run lands the order is
//! checked again against what is carried and the smithy (`smith/smithy.rs`,
//! `Inventory::check_smithing`), and `smith/land.rs` takes what it uses and
//! gives what it made. The sub-skills it used are practised either way. Then
//! the next run begins, until `count` runs are done or what it needs runs
//! out. Moving or being harmed calls it off, repeats and all
//! (`stop_collecting`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::item::ItemKind;
use shared::protocol::{Landed, ServerMessage};
use shared::smithing::{SMITH_PRACTICE, SmithChecked, SmithingOrder};

use super::Client;
use super::action::Action;
use super::bench::{faced_bench, wear_tool};
use super::give::practise;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use land::land_checked;
use smithy::{SmithyHere, smithy_here};

// Split into files (`cargo xtask lint` keeps files small).
mod land;
mod smithy;

/// `ClientMessage::Smith`: the order kept for when it begins, and Smith
/// asked for like any ability, one at a time. Always stays.
pub(super) fn ask_smith(client: &mut Client, mut order: SmithingOrder) -> bool {
    order.count = order.count.max(1);
    client.smithing = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.waiting.push_back(Action::UseAbility {
            ability: Ability::Smith,
            target: None,
        });
    }
    true
}

/// The smithy and one run of the kept order checked, or `None` if it can't
/// be run now.
fn checked(
    client: &Client,
    world: &mut ServerWorld,
    order: &SmithingOrder,
) -> Option<(SmithyHere, SmithChecked)> {
    let Ok(here) = smithy_here(client, world, order) else {
        debug!("Not smithing: not at the Forge asked for");
        return None;
    };
    let checked = (client.inventory).check_smithing(order, &here.smithy(), &client.sheet.skills);
    match checked {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not smithing: {why:?}");
            None
        }
    }
}

/// Smith asked for with the order kept (`smithing`): a run begins if what
/// is carried and the smithy allow it. Whether the client is still there,
/// and what it cost.
pub(super) fn start_smith(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.smithing.clone() else {
        return (true, 0);
    };
    let Some((_, checked)) = checked(client, world, &order) else {
        client.smithing = None;
        return (true, 0);
    };
    let tick = world.action_clock.ticks();
    let lands_in = checked.ticks();
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Smith,
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Smith,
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
pub(super) fn land_smith(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.smithing.take() else {
        return true;
    };
    let fizzled = |client: &mut Client| {
        client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Fizzled,
        })
    };
    let Some((_, checked)) = checked(client, world, &order) else {
        return fizzled(client);
    };
    let Some(made) = land_checked(client, world, &checked) else {
        return fizzled(client);
    };
    for path in checked.practised() {
        practise(client, path, SMITH_PRACTICE, tick);
    }
    wear_tools(client, world, &order, &checked);
    order.count -= 1;
    let left = order.count;
    if left > 0 {
        ask_smith(client, order);
    }
    client.unsaved = true;
    client.update_speed(tick);
    client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Smith { made, left },
        })
}

/// Wears every tool each step used (`tool_wear`): the Forge's, else carried;
/// the Small Anvil where it stood in for an anvil.
fn wear_tools(
    client: &mut Client,
    world: &mut ServerWorld,
    order: &SmithingOrder,
    checked: &SmithChecked,
) {
    let bench = faced_bench(client, order.bench);
    for step in &checked.steps {
        for &kind in step.step.tools() {
            let kind = match kind == ItemKind::Anvil && step.small_anvil {
                true => ItemKind::SmallAnvil,
                false => kind,
            };
            wear_tool(client, world, bench, |item| item.kind == kind);
        }
    }
}
