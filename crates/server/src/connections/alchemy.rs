//! A player running an Alchemy process (`Ability::Alchemy`, Alchemy plan PR 3):
//! the client sends an `AlchemyOrder` (`ClientMessage::Alchemy`), kept here
//! while each run winds up for the steps' times (`alchemy::run_ticks`). When a
//! run lands the order is checked again against what is carried
//! (`Inventory::check_alchemy`), the ingredients are used up, the chance and
//! luck are rolled from a fresh seed (`alchemy::outcome`), and the product is
//! given: a Paste, Ointment or Powder, or the liquids' bottles (a tincture's pure
//! alcohol's first) holding the potion, pure alcohol or Dye (one per 100 ml left),
//! the rest empty, and any Salt or Alum an Alembic left. The sub-skills used and
//! Herbalism are practised either way; a success teaches one herb effect (`alchemy::lesson`).
//! A fungus ground that harms by touch or breath harms the alchemist as picking
//! it would (`fungus_harm::handle_fungus`).
//! Then the next run begins, until `count` runs are done or the ingredients run
//! out. Moving or being harmed calls it off, repeats and all
//! (`stop_collecting`). `can_use` has already checked an apparatus is carried.
//! A run itself is anyone's (`alchemy/run.rs`): a hireling's too
//! (companions' home plan PR 12b).

use shared::ability::Ability;
use shared::alchemy::AlchemyOrder;
use shared::protocol::{Landed, ServerMessage};

use super::Client;
use super::action::Action;
use super::stand::Stand;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
pub(crate) use run::{alchemy_run, alchemy_ticks, check_alchemy};

// Split into files (`cargo xtask lint` keeps files small).
mod product;
mod run;
mod use_up;

/// `ClientMessage::Alchemy`: the order kept for when it begins, and Alchemy
/// asked for like any ability, one at a time. Always stays.
pub(super) fn ask_alchemy(client: &mut Client, order: AlchemyOrder) -> bool {
    if client.is_at(&Act::Alchemy) {
        return true;
    }
    client.alchemy = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.queue(Action::UseAbility {
            ability: Ability::Alchemy,
            target: None,
        });
    }
    true
}

/// Alchemy asked for with the order kept (`alchemy`): a run begins if what is
/// carried allows it. Whether the client is still there, and what it cost.
pub(super) fn start_alchemy(client: &mut Client, world: &mut ServerWorld) -> (bool, u32) {
    let Some(order) = client.alchemy.clone() else {
        return (true, 0);
    };
    if check_alchemy(Stand::of(client), client, world, &order).is_none() {
        client.alchemy = None;
        return (true, 0);
    }
    let tick = world.action_clock.ticks();
    let lands_in = alchemy_ticks(&order, &client.sheet.skills);
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act: Act::Alchemy,
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Alchemy,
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
pub(super) fn land_alchemy(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.alchemy.take() else {
        return true;
    };
    let Some(here) = check_alchemy(Stand::of(client), client, world, &order) else {
        return client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Fizzled,
        });
    };
    let (made, salt) = alchemy_run(client, world, (&order, &here), tick);
    order.count -= 1;
    let left = order.count;
    if left > 0 {
        ask_alchemy(client, order);
    }
    client.unsaved = true;
    client.update_speed(tick);
    client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed: Landed::Alchemy { made, salt, left },
        })
}
