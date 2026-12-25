//! A player at leatherwork (`Ability::Leatherwork`, leatherwork plan PR 5),
//! as woodworking is run (`woodwork.rs`): the client sends a
//! `LeatherworkOrder` (`ClientMessage::Leatherwork`), kept here while each
//! run winds up (`leatherwork::run_ticks`). When a run lands the order is
//! checked again against what is carried and the workshop
//! (`leatherwork/shop.rs`, `Inventory::check_leatherwork`): a tanning puts
//! the hide into the Vat with what it takes of each stack going in
//! (`leatherwork/tan.rs`), soaking on world time until taken out as leather
//! (`leatherwork/vat.rs`, `BenchAsk::Vat`); a making takes each piece's
//! grams, the thread's, the buckles and rivets, gives the bottles back
//! empty and the item made (`leatherwork/make.rs`). Each step's sub-skill
//! (tanning's Tanning) is practised either way. Then the next run begins,
//! until `count` runs are done or what it needs runs out. Moving or being
//! harmed calls it off, repeats and all (`stop_collecting`). A run itself
//! is anyone's (`leatherwork/run.rs`): a hireling's too (companions' home
//! plan PR 12a).

use shared::ability::Ability;
use shared::leatherwork::{LeatherJob, LeatherworkOrder, run_ticks};
use shared::protocol::{Landed, ServerMessage};

use super::Client;
use super::action::Action;
use super::stand::Stand;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
pub(crate) use run::{check_leatherwork, leatherwork_run};

// Split into files (`cargo xtask lint` keeps files small).
mod make;
mod run;
mod shop;
mod tan;
mod vat;

pub(super) use vat::answer_vat;

/// `ClientMessage::Leatherwork`: the order kept for when it begins, and
/// Leatherwork asked for like any ability, one at a time. Always stays.
pub(super) fn ask_leatherwork(client: &mut Client, mut order: LeatherworkOrder) -> bool {
    if client.is_at(&Act::Leatherwork) {
        return true;
    }
    order.count = order.count.max(1);
    client.leatherwork = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.queue(Action::UseAbility {
            ability: Ability::Leatherwork,
            target: None,
        });
    }
    true
}

/// Leatherwork asked for with the order kept (`leatherwork`): a run begins
/// if what is carried and the workshop allow it. Whether the client is
/// still there, and what it cost.
pub(super) fn start_leatherwork(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.leatherwork.clone() else {
        return (true, 0);
    };
    if check_leatherwork(Stand::of(client), client, world, &order).is_none() {
        client.leatherwork = None;
        return (true, 0);
    }
    let tick = world.action_clock.ticks();
    let lands_in = run_ticks(&order, &client.sheet.skills);
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Leatherwork,
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Leatherwork,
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
pub(super) fn land_leatherwork(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.leatherwork.take() else {
        return true;
    };
    let tanned = matches!(order.job, LeatherJob::Tan { .. });
    let ran = check_leatherwork(Stand::of(client), client, world, &order)
        .and_then(|checked| leatherwork_run(client, world, checked, tick));
    let Some(made) = ran else {
        return client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Fizzled,
        });
    };
    let bench = order.bench;
    order.count -= 1;
    let left = order.count;
    if left > 0 {
        ask_leatherwork(client, order);
    }
    client.unsaved = true;
    client.update_speed(tick);
    let landed = client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Leatherwork { made, left },
        });
    match tanned {
        true => landed && vat::tell_vat(client, world, bench),
        false => landed,
    }
}
