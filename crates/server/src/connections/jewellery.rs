//! A player at jewellery (`Ability::Jewellery`, jewellery plan PR 3), as
//! tailoring is run (`tailor.rs`): the client sends a `JewelleryOrder`
//! (`ClientMessage::Jewellery`), kept here while each run winds up
//! (`jewellery::run_ticks`). When a run lands the order is checked again
//! against what is carried and the workshop (`jewellery/shop.rs`,
//! `Inventory::check_jewellery`), then `jewellery/land.rs` takes what it uses
//! and gives what it makes: a cut stone, a piece reset, blanks or the ring
//! or necklace finished. Each step's sub-skill is practised; Gem Cutting is
//! learned on first working at a Lapidary Wheel, as its Lap is no item.
//! Then the next run begins, until `count` runs are done or what it needs
//! runs out. Moving or being harmed calls it off, repeats and all
//! (`stop_collecting`). A run itself is anyone's (`jewellery/run.rs`): a
//! hireling's too (companions' home plan PR 12b).

use shared::ability::Ability;
use shared::jewellery::JewelleryOrder;
use shared::protocol::{Landed, ServerMessage};

use super::Client;
use super::action::Action;
use super::stand::Stand;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
pub(crate) use run::{
    at_lapidary, check_jewellery, jewellery_run, jewellery_ticks, learn_gem_cutting,
};

// Split into files (`cargo xtask lint` keeps files small).
mod land;
mod run;
mod shop;

/// `ClientMessage::Jewellery`: the order kept for when it begins, and
/// Jewellery asked for like any ability, one at a time. Always stays.
pub(super) fn ask_jewellery(client: &mut Client, mut order: JewelleryOrder) -> bool {
    if client.is_at(&Act::Jewellery) {
        return true;
    }
    order.count = order.count.max(1);
    client.jewellery = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.queue(Action::UseAbility {
            ability: Ability::Jewellery,
            target: None,
        });
    }
    true
}

/// Jewellery asked for with the order kept (`jewellery`): a run begins if
/// what is carried and the workshop allow it. Whether the client is still
/// there, and what it cost.
pub(super) fn start_jewellery(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.jewellery.clone() else {
        return (true, 0);
    };
    let tick = world.action_clock.ticks();
    let lapidary = at_lapidary(Stand::of(client), world, &order);
    if learn_gem_cutting(client, lapidary, tick) {
        client.unsaved = true;
        if !client.send_sheet(tick) {
            return (false, 0);
        }
    }
    let Some((_, checked)) = check_jewellery(Stand::of(client), client, world, &order) else {
        client.jewellery = None;
        return (true, 0);
    };
    let lands_in = jewellery_ticks(&checked, &client.sheet.skills);
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Jewellery,
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Jewellery,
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
pub(super) fn land_jewellery(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.jewellery.take() else {
        return true;
    };
    let ran = check_jewellery(Stand::of(client), client, world, &order)
        .and_then(|(here, checked)| jewellery_run(client, world, (&here, &checked), tick));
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
        ask_jewellery(client, order);
    }
    client.unsaved = true;
    client.update_speed(tick);
    client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Jewellery { made, left },
        })
}
