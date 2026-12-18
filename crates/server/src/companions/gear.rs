//! Trading with one's own hireling through the trade window (companions plan
//! PR 13, companions' home plan PR 3). It carries anything there is room for
//! (`ServerWorld::hireling_will_carry`), changing into what is better for it
//! and locking that on (`ServerWorld::give_companion`), handing back what
//! that replaced, and anything there is no room for, into the receive box.
//! Anything it holds can be asked for (`take_asked`). What it is given
//! raises its morale by its worth against its wage, as coins given do (up to
//! the gift cap), and what it is asked for lowers it as much again, uncapped;
//! a trade that would leave it under `TAKING_FLOOR` is refused
//! (`may_trade`). One's own pet (PR 9) takes tack it can wear and whatever
//! its tack's pack has room for, coins too; its morale never moves for it.

use shared::companion::morale_rules::{after_trade, may_take};
use shared::id::Id;
use shared::item::Item;
use shared::trade::{Refusal, Share};

use super::leave::settle_changes;
use super::morale::own_hireling;
use crate::ServerWorld;
use crate::connections::Client;

/// What an item is worth in copper, rounded up as shown.
pub(crate) fn copper_worth(item: &Item) -> u64 {
    shared::value::copper_shown(shared::value::total(item))
}

/// Whether `item`, carried by the client, may go into a trade with `who`:
/// anything to anyone else; coins to their own hireling, or anything it
/// will carry.
pub(crate) fn hireling_takes(client: &Client, world: &ServerWorld, who: Id, item: Id) -> bool {
    let pet = super::morale::own_pet(client, who);
    let hireling = own_hireling(client, who) || pet;
    if !hireling && !super::morale::own_follower(client, who) {
        return true;
    }
    let Some(item) = client.inventory.member(item) else {
        return true; // Refused as not carried instead.
    };
    if item.kind.coin_value().is_some() && !pet {
        return true;
    }
    // Someone escorted takes only coins (PR 14).
    if !hireling {
        return false;
    }
    let Some(visit) = client.visit.as_ref() else {
        return false;
    };
    world.hireling_will_carry(visit.population(), who, item)
}

/// Whether the client's hireling `who` lets a trade give it things worth
/// `given` copper and take things worth `taken`: refused if its morale
/// would be left under the floor.
pub(crate) fn may_trade(client: &Client, who: Id, given: u64, taken: u64) -> Result<(), Refusal> {
    if super::morale::own_pet(client, who) {
        return Ok(());
    }
    let kept = client.companions.kept.iter();
    let found = kept.map(|kept| &kept.save.companion).find(|c| c.id == who);
    match found {
        Some(companion) if !may_take(companion.morale, given, taken, companion.gift_wage()) => {
            Err(Refusal::TooUnhappy)
        }
        _ => Ok(()),
    }
}

/// `items` handed over to the client's own hireling `who`: each carried or
/// changed into, what there is no room for and what came off put in `back`
/// (for the receive box). What it took is worth so much copper.
pub(crate) fn give_gear(
    client: &mut Client,
    world: &mut ServerWorld,
    who: Id,
    items: Vec<Item>,
    back: &mut Vec<Item>,
) -> u64 {
    let place = client.visit.as_ref().map(|visit| visit.population());
    let mut worth = 0;
    for item in items {
        let given = match place {
            Some(place) => {
                let value = copper_worth(&item);
                world
                    .give_companion(place, who, item)
                    .map(|off| (off, value))
            }
            None => Err(item),
        };
        match given {
            Ok((off, value)) => {
                worth += value;
                back.extend(off);
            }
            Err(item) => back.push(item),
        }
    }
    client.unsaved = true;
    worth
}

/// What was asked of the client's hireling `who` taken out of its gear, into
/// `taken`: what it was worth in copper.
pub(crate) fn take_asked(
    client: &mut Client,
    world: &mut ServerWorld,
    who: Id,
    asked: &[Share],
    taken: &mut Vec<Item>,
) -> u64 {
    let Some(place) = client.visit.as_ref().map(|visit| visit.population()) else {
        return 0;
    };
    let mut worth = 0;
    for &share in asked {
        if let Some(item) = world.take_from_hireling(place, who, share) {
            worth += copper_worth(&item);
            taken.push(item);
        }
    }
    client.unsaved = true;
    worth
}

/// The client's hireling `who` was given things worth `given` copper and
/// asked for things worth `taken` in a trade: its gear saved and its morale
/// moved (`after_trade`). `false` if the client has gone.
pub(crate) fn traded(
    client: &mut Client,
    world: &mut ServerWorld,
    who: Id,
    given: u64,
    taken: u64,
) -> bool {
    let place = client.visit.as_ref().map(|visit| visit.population());
    let found = (client.companions.kept.iter_mut().enumerate())
        .find(|(_, kept)| kept.save.companion.id == who);
    let Some((i, kept)) = found else {
        return true;
    };
    if let Some(gear) = place.and_then(|place| world.take_gear_change(place, who)) {
        kept.save.gear = Some(gear);
    }
    let companion = &mut kept.save.companion;
    let wage = companion.gift_wage();
    if companion.kind == shared::companion::CompanionKind::Hireling {
        companion.morale = after_trade(companion.morale, given, taken, wage);
    }
    bevy::log::info!(
        "{} traded with companion {who:?}: gave {given} copper's worth, took {taken}",
        client.in_log()
    );
    settle_changes(client, world, &[i])
}
