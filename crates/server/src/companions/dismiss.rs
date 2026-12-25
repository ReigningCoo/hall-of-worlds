//! Letting a companion go (companions' home plan PR 3): a hireling hands
//! back what its owner locked on it, as theirs to choose, into the receive
//! box, unlocked; it keeps the rest. The share of coins it is owed is
//! paid first (owner): one its owner can't pay stays, unless its morale runs
//! out, as it does once enough wages are missed (`leave.rs`). Someone escorted
//! goes only with its quest (companions plan PR 14).

use shared::companion::{CompanionKind, CompanionRefusal};
use shared::id::Id;
use shared::item::{Inventory, Item, PayRefused};

use super::tell::{tell_all, tell_refused};
use crate::ServerWorld;
use crate::connections::Client;

/// Lets companion `id` go: it leaves the level, and is no longer theirs.
/// `false` if the client has gone.
pub(super) fn dismiss(client: &mut Client, world: &mut ServerWorld, id: Id) -> bool {
    let Some(index) = (client.companions.kept.iter()).position(|k| k.save.companion.id == id)
    else {
        return tell_refused(client, CompanionRefusal::NotYours);
    };
    if client.companions.kept[index].save.companion.kind == CompanionKind::Escort {
        return tell_refused(client, CompanionRefusal::EscortStays);
    }
    // Coins it was bringing are theirs, its share of them owed.
    super::tricks::coins_back(client, world, id);
    let Some(index) = (client.companions.kept.iter()).position(|k| k.save.companion.id == id)
    else {
        return true;
    };
    match pay_owed(client, world, index) {
        Ok(false) => {}
        Ok(true) if client.send_inventory() => {}
        Ok(true) => return false,
        Err(why) => return tell_refused(client, why),
    }
    let save = &client.companions.kept[index].save;
    let here = client.visit.as_ref().map(|visit| visit.population());
    let gear = here
        .and_then(|place| world.companion_held(place, id))
        .or_else(|| save.gear.clone());
    let back = gear.as_ref().map(locked_in).unwrap_or_default();
    client.companions.kept.remove(index);
    world.take_escortee(id);
    client.unsaved = true;
    bevy::log::info!(
        "{} let companion {id:?} go, {} locked things handed back",
        client.in_log(),
        back.len()
    );
    crate::connections::hand_to_receive_box(client, back) && tell_all(client, world)
}

/// Pays companion `index` the share of coins it is owed, from the coins its
/// owner carries, or while it is kept at the inn from the room chest first as
/// its wage is: whether any carried were spent, or why it can't be paid.
fn pay_owed(
    client: &mut Client,
    world: &mut ServerWorld,
    index: usize,
) -> Result<bool, CompanionRefusal> {
    let save = &client.companions.kept[index].save;
    let (copper, kept) = (save.companion.owed_share, save.at_inn);
    if copper == 0 {
        return Ok(false);
    }
    let from_chest = kept && super::chest_pay::pay_from_chest(client, world, copper);
    if !from_chest {
        let mut inventory = client.inventory.clone();
        let made_at = Some(world.made_now());
        (inventory.pay_coins(copper, world.stacks, made_at, &mut crate::ids::new_id)).map_err(
            |refused| match refused {
                PayRefused::NotEnough => CompanionRefusal::OwedShare { copper },
                PayRefused::NoRoom => CompanionRefusal::NoRoomForChange,
            },
        )?;
        client.inventory = inventory;
    }
    client.companions.kept[index].save.companion.paid();
    client.unsaved = true;
    Ok(!from_chest)
}

/// What is locked in `gear`, each with all in it, unlocked: the outermost
/// of anything locked inside something locked.
fn locked_in(gear: &Inventory) -> Vec<Item> {
    fn gather(item: &Item, found: &mut Vec<Item>) {
        if item.locked {
            let mut back = item.clone();
            back.set_locked(false);
            found.push(back);
        } else {
            (item.contents.iter()).for_each(|placed| gather(&placed.item, found));
        }
    }
    let mut found = Vec::new();
    (gear.clone().spilled().iter()).for_each(|item| gather(item, &mut found));
    found
}
