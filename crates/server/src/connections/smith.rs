//! A player smithing (`Ability::Smith`, smithing plan PR 3), as woodworking
//! is run (`woodwork.rs`): the client sends a `SmithingOrder`
//! (`ClientMessage::Smith`), kept here while each run winds up for its
//! steps' times (`SmithChecked::seconds`). When a run lands the order is
//! checked again against what is carried and the smithy (`smith/smithy.rs`,
//! `Inventory::check_smithing`), and `smith/land.rs` takes what it uses and
//! gives what it made. The sub-skills it used are practised either way. Then
//! the next run begins, until `count` runs are done or what it needs runs
//! out. Moving or being harmed calls it off, repeats and all
//! (`stop_collecting`). A run itself is anyone's (`smith/run.rs`): a
//! hireling's too (companions' home plan PR 12a).

use shared::ability::Ability;
use shared::protocol::{Landed, ServerMessage};
use shared::smithing::SmithingOrder;

use super::Client;
use super::action::Action;
use super::stand::Stand;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
pub(crate) use run::{check_smith, smith_run};

// Split into files (`cargo xtask lint` keeps files small).
mod land;
mod run;
mod smithy;

/// `ClientMessage::Smith`: the order kept for when it begins, and Smith
/// asked for like any ability, one at a time. Always stays.
pub(super) fn ask_smith(client: &mut Client, mut order: SmithingOrder) -> bool {
    if client.is_at(&Act::Smith) {
        return true;
    }
    order.count = order.count.max(1);
    client.smithing = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.queue(Action::UseAbility {
            ability: Ability::Smith,
            target: None,
        });
    }
    true
}

/// Smith asked for with the order kept (`smithing`): a run begins if what
/// is carried and the smithy allow it. Whether the client is still there,
/// and what it cost.
pub(super) fn start_smith(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.smithing.clone() else {
        return (true, 0);
    };
    let Some((_, checked)) = check_smith(Stand::of(client), client, world, &order) else {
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
    let ran = check_smith(Stand::of(client), client, world, &order)
        .and_then(|(here, checked)| smith_run(client, world, (&here, &checked), tick));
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
