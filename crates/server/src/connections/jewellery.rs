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
//! (`stop_collecting`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::alchemy::CERTAIN;
use shared::jewellery::{GEM_CUTTING, JEWEL_PRACTICE, JewelChecked, JewelleryOrder, run_ticks};
use shared::protocol::{Landed, ServerMessage};
use shared::rng::Seed;
use shared::skill::SkillId;

use super::Client;
use super::action::Action;
use super::bench::{faced_bench, wear_tool};
use super::give::practise;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::ids::new_id;
use shop::{ShopHere, jewelshop_here};

// Split into files (`cargo xtask lint` keeps files small).
mod land;
mod shop;

/// `ClientMessage::Jewellery`: the order kept for when it begins, and
/// Jewellery asked for like any ability, one at a time. Always stays.
pub(super) fn ask_jewellery(client: &mut Client, mut order: JewelleryOrder) -> bool {
    order.count = order.count.max(1);
    client.jewellery = Some(order);
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.waiting.push_back(Action::UseAbility {
            ability: Ability::Jewellery,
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
    order: &JewelleryOrder,
) -> Option<(ShopHere, JewelChecked)> {
    let Ok(here) = jewelshop_here(client, world, order) else {
        debug!("Not at jewellery: not at the bench asked for");
        return None;
    };
    let skills = &client.sheet.skills;
    match (client.inventory).check_jewellery(order, &here.shop(), skills) {
        Ok(checked) => Some((here, checked)),
        Err(why) => {
            debug!("Not at jewellery: {why:?}");
            None
        }
    }
}

/// Gem Cutting learned on first working at a Lapidary Wheel (its Lap is
/// no item to learn it by carrying): whether it was new.
fn learn_gem_cutting(client: &mut Client, here: &ShopHere) -> bool {
    let Some(id) = SkillId::find(GEM_CUTTING) else {
        return false;
    };
    if !here.lapidary || client.sheet.skills.knows(id) {
        return false;
    }
    client.sheet.skills.practise(id, 1);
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
    if let Ok(here) = jewelshop_here(client, world, &order)
        && learn_gem_cutting(client, &here)
    {
        client.unsaved = true;
        if !client.send_sheet(tick) {
            return (false, 0);
        }
    }
    let Some((_, checked)) = checked(client, world, &order) else {
        client.jewellery = None;
        return (true, 0);
    };
    let skills = &client.sheet.skills;
    let lands_in = run_ticks(
        &checked.steps,
        checked.links_chain(),
        checked.cutting(),
        skills,
    );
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
pub(super) fn land_jewellery(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(mut order) = client.jewellery.take() else {
        return true;
    };
    let Some((here, checked)) = checked(client, world, &order) else {
        return fizzled(client);
    };
    let mut rng = Seed::new(new_id().seed().value()).rng();
    let rolls = (
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
    );
    let Some(made) = land::land_checked(client, world, (&here, &checked), rolls) else {
        return fizzled(client);
    };
    for step in &checked.steps {
        practise(client, step.tool.sub_skill(), JEWEL_PRACTICE, tick);
        let (bench, tool) = (faced_bench(client, order.bench), step.tool.item());
        wear_tool(client, world, bench, |item| tool == Some(item.kind));
    }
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
