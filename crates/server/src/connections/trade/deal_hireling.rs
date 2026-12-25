//! Trading with one's own hireling (companions' home plan PR 3): its side is
//! what is asked of it, from all it holds (carried or worn, and what is in
//! what it wears), told as a shop's stock is (`TradeStock`) and asked for as
//! stock is bought (`TradeAsk::Buy`, `Unbuy`). What is asked must still be
//! held, and a trade that would leave its morale under the floor is refused
//! (`companions::may_trade`); settled, what was asked comes out of its gear
//! into the receive box.

use shared::id::Id;
use shared::item::{Inventory, Item};
use shared::trade::{BoxPlace, Offer, Refusal, Share};

use super::Dealing;
use crate::ServerWorld;
use crate::companions::{copper_worth, own_carrier};
use crate::connections::Client;

/// All `gear` holds, each thing with all in it, and what is in what it
/// wears or carries too, to ask for one by one.
pub(super) fn held_items(gear: &Inventory) -> Vec<Item> {
    fn with_inside(item: &Item, all: &mut Vec<Item>) {
        all.push(item.clone());
        (item.contents.iter()).for_each(|placed| with_inside(&placed.item, all));
    }
    let mut all = Vec::new();
    (gear.clone().spilled().iter()).for_each(|item| with_inside(item, &mut all));
    all
}

/// What the client's own hireling or pet `who` holds now, if it is theirs
/// and up.
pub(super) fn held_by(client: &Client, world: &ServerWorld, who: Id) -> Option<Inventory> {
    if !own_carrier(client, who) {
        return None;
    }
    world.companion_held(client.visit.as_ref()?.population(), who)
}

/// The client's trade with their own hireling, when it is one: its gear
/// seen afresh, and what is no longer held taken off its side. Whether
/// anything changed.
pub(super) fn follow_held(client: &mut Client, world: &ServerWorld) -> bool {
    let Some(dealing) = client.trade.dealing.as_ref().filter(|deal| deal.npc) else {
        return false;
    };
    let gear = held_by(client, world, dealing.with);
    let held = gear.as_ref().map(held_items);
    let dealing = client.trade.dealing.as_mut().expect("checked above");
    let mut changed = dealing.held != held;
    dealing.held = held;
    let gone: Vec<Id> = (dealing.asked.offers.iter())
        .filter(|offer| {
            gear.as_ref()
                .is_none_or(|gear| gear.share_of(offer.share()).is_none())
        })
        .map(|offer| offer.item)
        .collect();
    changed |= !gone.is_empty();
    gone.iter().for_each(|&item| dealing.asked.take_back(item));
    if let Some(gear) = &gear {
        changed |= dealing.asked.drop_inside(gear);
    }
    changed
}

/// Something the client's own hireling holds asked for, where `at` says on
/// its side (none: the first free place), all of a stack.
pub(super) fn ask(
    client: &mut Client,
    world: &ServerWorld,
    item: Id,
    at: Option<BoxPlace>,
) -> Result<(), Refusal> {
    let dealing = client.trade.dealing.clone().ok_or(Refusal::NotHere)?;
    let gear = held_by(client, world, dealing.with).ok_or(Refusal::NotHere)?;
    let found = gear.member(item).ok_or(Refusal::NotStocked)?;
    let share = Share {
        item,
        count: if found.is_counted() { found.count } else { 1 },
    };
    let mut asked = dealing.asked.clone();
    let offer = match at {
        Some(at) => Offer {
            item,
            count: share.count,
            x: at.x,
            y: at.y,
            rotation: at.rotation,
        },
        None => asked
            .first_free_asked(share, &gear)
            .ok_or(Refusal::NoRoom)?,
    };
    asked.ask(offer, &gear)?;
    let given = given_worth(client, world, &dealing);
    crate::companions::may_trade(client, dealing.with, given, asked_worth(&asked, &gear))?;
    let dealing = client.trade.dealing.as_mut().expect("checked above");
    dealing.asked = asked;
    dealing.side.locked = false;
    Ok(())
}

/// Something asked of the client's own hireling asked for no longer.
pub(super) fn unask(client: &mut Client, item: Id) {
    if let Some(dealing) = client.trade.dealing.as_mut() {
        dealing.asked.take_back(item);
        dealing.side.locked = false;
    }
}

/// What the client offers its own hireling in `dealing` is worth in copper:
/// coins, and only those things it would keep, given one after another.
pub(super) fn given_worth(client: &Client, world: &ServerWorld, dealing: &Dealing) -> u64 {
    let offered =
        (dealing.side.offers.iter()).filter_map(|offer| client.inventory.share_of(offer.share()));
    let (coins, gifts): (Vec<Item>, Vec<Item>) =
        offered.partition(|item| item.kind.coin_value().is_some());
    let place = client.visit.as_ref().map(|visit| visit.population());
    let kept = place.map_or(Vec::new(), |place| {
        world.would_keep(place, dealing.with, gifts)
    });
    coins.iter().chain(&kept).map(copper_worth).sum()
}

/// What is asked on `asked` of a hireling holding `gear` is worth in copper.
pub(super) fn asked_worth(asked: &shared::trade::Side, gear: &Inventory) -> u64 {
    (asked.offers.iter())
        .filter_map(|offer| gear.share_of(offer.share()))
        .map(|item| copper_worth(&item))
        .sum()
}
