//! Gear given to one's own hireling through the trade window (companions
//! plan PR 13): it shows interest only in what is better for it (the looting
//! rules: `ServerWorld::hireling_wants`), refusing the rest as it is offered;
//! on completing it changes into what it took (`ServerWorld::give_companion`),
//! handing back what that replaced, and anything it no longer wants, into
//! the receive box. What it took raises its morale by its worth against its
//! wage, as coins given do (up to the gift cap).

use shared::companion::morale_rules::gift_raise;
use shared::id::Id;
use shared::item::Item;

use super::leave::settle_changes;
use super::morale::own_hireling;
use crate::ServerWorld;
use crate::connections::Client;

/// What an item is worth in copper, rounded up as shown.
pub(crate) fn copper_worth(item: &Item) -> u64 {
    shared::value::copper_shown(shared::value::total(item))
}

/// Whether `item`, carried by the client, may go into a trade with `who`:
/// anything to anyone else; coins to their own hireling, or what it wants.
pub(crate) fn hireling_takes(client: &Client, world: &ServerWorld, who: Id, item: Id) -> bool {
    let hireling = own_hireling(client, who);
    if !hireling && !super::morale::own_follower(client, who) {
        return true;
    }
    let Some(item) = client.inventory.member(item) else {
        return true; // Refused as not carried instead.
    };
    if item.kind.coin_value().is_some() {
        return true;
    }
    // Someone escorted takes only coins (PR 14).
    if !hireling {
        return false;
    }
    let Some(visit) = client.visit.as_ref() else {
        return false;
    };
    world.hireling_wants(visit.population(), who, item)
}

/// `items` handed over to the client's own hireling `who`: each it still
/// wants taken and changed into, the rest and what came off put in `back`
/// (for the receive box); its morale raised by what it took. `false` if the
/// client has gone.
pub(crate) fn give_gear(
    client: &mut Client,
    world: &mut ServerWorld,
    who: Id,
    items: Vec<Item>,
    back: &mut Vec<Item>,
) -> bool {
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
    let found = (client.companions.kept.iter_mut().enumerate())
        .find(|(_, kept)| kept.save.companion.id == who);
    let Some((i, kept)) = found else {
        return true;
    };
    if let Some(gear) = place.and_then(|place| world.take_gear_change(place, who)) {
        kept.save.gear = Some(gear);
    }
    let companion = &mut kept.save.companion;
    companion.morale.gift(gift_raise(worth, companion.pay.wage));
    bevy::log::info!(
        "{} gave companion {who:?} gear worth {worth} copper",
        client.in_log()
    );
    settle_changes(client, world, &[i])
}
