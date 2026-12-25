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
//! (`stop_collecting`). A run itself is anyone's (`tailor/run.rs`): a
//! hireling's too (companions' home plan PR 12a).

use shared::ability::Ability;
use shared::protocol::{Landed, ServerMessage};
use shared::tailoring::TailoringOrder;

use super::Client;
use super::action::Action;
use super::stand::Stand;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
pub(crate) use run::{check_tailor, tailor_run, tailor_ticks};

// Split into files (`cargo xtask lint` keeps files small).
mod land;
mod run;
mod shop;

/// `ClientMessage::Tailor`: the order kept for when it begins, and Tailor
/// asked for like any ability, one at a time. Always stays.
pub(super) fn ask_tailor(client: &mut Client, mut order: TailoringOrder) -> bool {
    if client.is_at(&Act::Tailor) {
        return true;
    }
    order.count = order.count.max(1);
    client.tailoring = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.queue(Action::UseAbility {
            ability: Ability::Tailor,
            target: None,
        });
    }
    true
}

/// Tailor asked for with the order kept (`tailoring`): a run begins if what
/// is carried and the workshop allow it. Whether the client is still there,
/// and what it cost.
pub(super) fn start_tailor(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.tailoring.clone() else {
        return (true, 0);
    };
    let Some((here, checked)) = check_tailor(Stand::of(client), client, world, &order) else {
        client.tailoring = None;
        return (true, 0);
    };
    let tick = world.action_clock.ticks();
    let lands_in = tailor_ticks(&here, &checked, &client.sheet.skills);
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

/// A run's wind-up is over: what it makes from what is still carried, or
/// nothing if that changed; the next run asked for if any are left.
/// `false` if the client has gone.
pub(super) fn land_tailor(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.tailoring.take() else {
        return true;
    };
    let ran = check_tailor(Stand::of(client), client, world, &order)
        .and_then(|(here, checked)| tailor_run(client, world, (&here, &checked), tick));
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
