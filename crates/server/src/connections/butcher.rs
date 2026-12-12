//! Butchering corpses (`ClientMessage::Butcher`, `shared::butchery`), in turn
//! with the player's steps: looking into a corpse in reach answers what is
//! left as this player would take it; taking a part begins at once
//! (`ButcherNews::Started`, spending `take_cost`) and is done when its time
//! has passed (`take.rs`), unless it has gone or is beyond them by then.
//! Plain refusals come at once and cost nothing.

use bevy::prelude::*;
use shared::butchery::{BUTCHERY, Taking};
use shared::door::door_cost;
use shared::herb::{skill_percent, skill_value};
use shared::id::Id;
use shared::protocol::{Busy, ButcherAsk, ButcherNews, ServerMessage};

use super::Client;
use super::action::Action;
use crate::ServerWorld;
use crate::combat::ticks_for;
use crate::corpses::CorpseSave;

mod take;

/// What taking one part costs in time: as long as three steps.
fn take_cost() -> u32 {
    3 * door_cost()
}

/// Answers a `ButcherAsk`; `now` for a part's taking once its time has
/// passed. Whether the client is still there, and what it cost.
pub(super) fn act(
    client: &mut Client,
    world: &mut ServerWorld,
    ask: ButcherAsk,
    now: bool,
) -> (bool, u32) {
    match ask {
        ButcherAsk::Look { corpse } => (show_parts(client, world, corpse), 0),
        ButcherAsk::Take { corpse, slot } if now => take::take_now(client, world, corpse, slot),
        ButcherAsk::Take { corpse, slot } => start(client, world, corpse, slot),
    }
}

/// The player's Butchery, in whole percent.
fn butchery(client: &Client) -> u8 {
    skill_percent(skill_value(&client.sheet.skills, BUTCHERY)).min(100) as u8
}

/// The corpse with this id on the player's level, if it is still there and
/// in their reach (`shared::ground::in_reach`, as a bag).
fn in_reach<'a>(
    client: &Client,
    world: &'a mut ServerWorld,
    corpse: Id,
) -> Option<&'a mut CorpseSave> {
    let visit = client.visit.as_ref()?;
    let level = world.site_mut(visit.id()).levels.get_mut(&visit.index())?;
    let found = level.corpses.get_mut(&corpse)?;
    let now = crate::quests::unix_now().max(0) as u64;
    let near = shared::ground::in_reach(client.size(), visit.spot(), found.look.at);
    let loot = found.holds(&level.ground);
    (near && !found.gone(now, loot)).then_some(found)
}

/// Refuses, saying why in the log. Whether the client is still there.
fn refuse(client: &mut Client, corpse: Id, slot: Option<u8>, why: &str) -> bool {
    info!("Refused butchering corpse {corpse:?}: {why}");
    let refused = ButcherNews::Refused { corpse, slot };
    client.link.send(&ServerMessage::Butcher(refused))
}

/// Tells the player what is left in a corpse, or refuses.
fn show_parts(client: &mut Client, world: &mut ServerWorld, corpse: Id) -> bool {
    let skill = butchery(client);
    let Some(found) = in_reach(client, world, corpse) else {
        return refuse(client, corpse, None, "gone or out of reach");
    };
    let parts = found.corpse.offers(skill);
    let news = ButcherNews::Parts { corpse, parts };
    client.link.send(&ServerMessage::Butcher(news))
}

/// Begins taking a part, or refuses it at once.
fn start(client: &mut Client, world: &mut ServerWorld, corpse: Id, slot: u8) -> (bool, u32) {
    let skill = butchery(client);
    let found = in_reach(client, world, corpse);
    let offer = found.and_then(|found| found.corpse.offer(slot, skill));
    match offer.map(|offer| offer.taking) {
        None => (
            refuse(client, corpse, Some(slot), "no such part in reach"),
            0,
        ),
        Some(Taking::Beyond) => (refuse(client, corpse, Some(slot), "beyond their skill"), 0),
        Some(Taking::At(_)) => {
            let ask = ButcherAsk::Take { corpse, slot };
            client
                .waiting
                .push_front(Action::Butcher { ask, now: true });
            let takes = ticks_for(take_cost(), client.speed) as u32;
            let started = ButcherNews::Started {
                corpse,
                slot,
                takes,
            };
            let told = client.link.send(&ServerMessage::Butcher(started))
                && client.tell_busy(Busy::Butcher, takes);
            (told, take_cost())
        }
    }
}
