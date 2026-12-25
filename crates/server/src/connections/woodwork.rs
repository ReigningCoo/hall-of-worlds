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
//! or being harmed calls it off, repeats and all (`stop_collecting`). A run
//! itself is anyone's (`woodwork/run.rs`): a hireling's too (companions'
//! home plan PR 12a).

use shared::ability::Ability;
use shared::protocol::{Landed, ServerMessage};
use shared::woodwork::{WoodworkOrder, run_ticks};

use super::Client;
use super::action::Action;
use super::stand::Stand;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
pub(crate) use run::{check_woodwork, woodwork_run};

// Split into files (`cargo xtask lint` keeps files small).
mod make;
mod run;
mod shop;

/// `ClientMessage::Woodwork`: the order kept for when it begins, and
/// Woodwork asked for like any ability, one at a time. Always stays.
pub(super) fn ask_woodwork(client: &mut Client, mut order: WoodworkOrder) -> bool {
    if client.is_at(&Act::Woodwork) {
        return true;
    }
    order.count = order.count.max(1);
    client.woodwork = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.queue(Action::UseAbility {
            ability: Ability::Woodwork,
            target: None,
        });
    }
    true
}

/// Woodwork asked for with the order kept (`woodwork`): a run begins if
/// what is carried and the workshop allow it. Whether the client is still
/// there, and what it cost.
pub(super) fn start_woodwork(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.woodwork.clone() else {
        return (true, 0);
    };
    if check_woodwork(Stand::of(client), client, world, &order).is_none() {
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
    let ran = check_woodwork(Stand::of(client), client, world, &order)
        .and_then(|(here, checked)| woodwork_run(client, world, (&here, checked), tick));
    let Some(made) = ran else {
        return client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Fizzled,
        });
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
