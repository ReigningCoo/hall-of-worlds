//! Players at glassblowing and pottery (`Ability::Glassblowing`,
//! `Ability::Pottery`, glass and pottery plan PR 4), as jewellery is run
//! (`jewellery.rs`): the client sends an order (`ClientMessage::Glassblow`,
//! `ClientMessage::Pottery`), kept here while each run winds up. When a run
//! lands the order is checked again against what is carried and the
//! workshop (`shop.rs`, `Inventory::check_glassblowing`, `check_pottery`),
//! then `glass_land.rs` or `pottery_land.rs` takes what it uses and gives
//! what it makes. Each step's sub-skill is practised, so the lehr's
//! Annealing, the wheel's Throwing and the kiln's Firing are learned by
//! working at their benches. Then the next run begins, until `count` runs
//! are done or what it needs runs out. Moving or being harmed calls it off
//! (`stop_collecting`).

use shared::ability::Ability;
use shared::alchemy::CERTAIN;
use shared::glassblowing::GlassblowingOrder;
use shared::item::{Item, Quality};
use shared::pottery::PotteryOrder;
use shared::protocol::{Crafted, Landed, ServerMessage};
use shared::rng::Seed;

use super::Client;
use super::action::Action;
use super::hands::Hands;
use crate::ServerWorld;
use crate::combat::{Act, Pending};
use crate::ids::new_id;

pub(super) use glass::{land_glass, start_glass};
pub(super) use pottery::{land_pottery, start_pottery};
pub(crate) use run::{check_glass, check_pottery, glass_run, pottery_run};

// Split into files (`cargo xtask lint` keeps files small).
mod glass;
mod glass_land;
mod pottery;
mod pottery_land;
mod run;
mod shop;
mod take;

/// The orders a client keeps while they run.
#[derive(Default)]
pub(super) struct Orders {
    pub(super) glass: Option<GlassblowingOrder>,
    pub(super) pottery: Option<PotteryOrder>,
}

/// `ClientMessage::Glassblow`: the order kept for when it begins, and
/// Glassblowing asked for like any ability. Always stays.
pub(super) fn ask_glass(client: &mut Client, mut order: GlassblowingOrder) -> bool {
    if client.is_at(&Act::Glassblow) {
        return true;
    }
    order.count = order.count.max(1);
    client.glass_pottery.glass = Some(order);
    ask(client, Ability::Glassblowing)
}

/// `ClientMessage::Pottery`: as `ask_glass`.
pub(super) fn ask_pottery(client: &mut Client, mut order: PotteryOrder) -> bool {
    if client.is_at(&Act::Pottery) {
        return true;
    }
    order.count = order.count.max(1);
    client.glass_pottery.pottery = Some(order);
    ask(client, Ability::Pottery)
}

/// The ability asked for, one at a time.
fn ask(client: &mut Client, ability: Ability) -> bool {
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.queue(Action::UseAbility {
            ability,
            target: None,
        });
    }
    true
}

/// A run winding up for `lands_in` ticks: whether the client is still
/// there, and what it cost.
fn begin(
    client: &mut Client,
    world: &ServerWorld,
    (ability, act): (Ability, Act),
    lands_in: u64,
) -> (bool, u32) {
    let tick = world.action_clock.ticks();
    client.fight.pending = Some(Pending {
        target: client.entity_id(),
        act,
        lands_at: tick + lands_in,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability,
        target: None,
        lands_in: lands_in as u32,
        ready_in: lands_in as u32,
    });
    // As long as the wind-up, so the player acts again once it lands.
    let cost = (lands_in * u64::from(client.speed)).min(u64::from(u32::MAX)) as u32;
    (stayed, cost)
}

/// The chance and luck rolls for one run.
fn rolls() -> (u32, u32) {
    let mut rng = Seed::new(new_id().seed().value()).rng();
    (
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
        rng.range_u64(0, u64::from(CERTAIN)) as u32,
    )
}

/// Tells the client a run made nothing because what it needs changed.
fn fizzled(client: &mut Client) -> bool {
    client.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: None,
        landed: Landed::Fizzled,
    })
}

/// Gives what was made: what to tell of it.
fn given(hands: &mut impl Hands, world: &mut ServerWorld, made: Vec<Item>) -> Crafted {
    let Some(first) = made.first() else {
        return Crafted::Failed;
    };
    let told = Crafted::Made {
        kind: first.kind,
        count: made.len() as u32,
        quality: first.quality.unwrap_or(Quality::Common),
    };
    hands.show_made(first);
    for item in made {
        hands.give(world, item);
    }
    told
}

/// A run landed: the client told of it and of what it carries now. `false`
/// if the client has gone.
fn landed(client: &mut Client, world: &ServerWorld, landed: Landed) -> bool {
    let tick = world.action_clock.ticks();
    client.unsaved = true;
    client.update_speed(tick);
    client.send_inventory()
        && client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: None,
            landed,
        })
}

#[cfg(test)]
mod failed_tests;
