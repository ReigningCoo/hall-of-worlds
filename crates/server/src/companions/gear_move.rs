//! Moving things on a hireling's Character panel (companions' home plan PR
//! 8, `CompanionAsk::Move`): between what its owner carries, the chest (or
//! wardrobe) in their own room and its pack or body, only in that room at
//! The Way Inn with it there (`sheet::room_place`). What it is made to wear
//! is locked on; what is taken from it comes back unlocked. Giving raises
//! its morale by the worth and taking lowers it, as trading does
//! (`morale_rules::after_trade`); a taking that would leave it under
//! `TAKING_FLOOR` is refused. A pet's are its tack and what that holds
//! (PR 9, `shared::tack`): no morale moves for them.

use shared::companion::morale_rules::{after_trade, may_take};
use shared::companion::{CompanionKind, CompanionRefusal, GearPlace};
use shared::furniture::Held;
use shared::id::Id;
use shared::item::{Inventory, StackLimits};
use shared::wear::WearAt;

use super::gear::copper_worth;
use super::sheet::room_place;
use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::give::give;
use crate::ids::new_id;
use crate::sites::{keep_held, lay_down_held, take_up_held};
use crate::storage::SiteId;

mod places;

use places::{from_carried, into_carried, own_chest, put_on};

/// Where the companion is and what it holds: its place and its gear.
type Theirs = ((SiteId, u32), Inventory);

/// Moves `item` from `from` to `to` for the client's hireling or pet `who`.
pub(super) fn move_gear(
    client: &mut Client,
    world: &mut ServerWorld,
    (who, item): (Id, Id),
    (from, to): (GearPlace, GearPlace),
) -> Result<(), CompanionRefusal> {
    let kind = (client.companions.kept.iter())
        .find(|kept| kept.save.companion.id == who)
        .map(|kept| kept.save.companion.kind)
        .ok_or(CompanionRefusal::NotYours)?;
    let pet = match kind {
        CompanionKind::Hireling => false,
        CompanionKind::Pet => true,
        CompanionKind::Escort => return Err(CompanionRefusal::NotHireling),
    };
    let place = room_place(client, world, who)?;
    let gear = (world.companion_view(who).and_then(|view| view.gear))
        .ok_or(CompanionRefusal::NotHireling)?;
    let theirs = (place, gear);
    let worth = match (from.is_theirs(), to.is_theirs()) {
        (true, true) => return shift(world, theirs, (who, item), to),
        (true, false) => -(take(client, world, theirs, (who, item), (to, pet))? as i64),
        (false, true) => give_them(client, world, theirs, (who, item), (from, to))? as i64,
        (false, false) => return Err(CompanionRefusal::NotYours),
    };
    settle(client, world, place, who, if pet { 0 } else { worth });
    Ok(())
}

/// Put on or taken off, within its own things.
fn shift(
    world: &mut ServerWorld,
    (place, gear): Theirs,
    (who, item): (Id, Id),
    to: GearPlace,
) -> Result<(), CompanionRefusal> {
    let worn = gear.worn.iter().any(|one| one.id == item);
    let done = match (to, worn) {
        (GearPlace::Worn, false) => world.change_companion_gear(place, who, |gear| {
            let limits = StackLimits::default();
            let worn = gear.wear_swapping_at(item, WearAt::Usual, false, limits);
            worn.map_err(|_| CompanionRefusal::CantWear)?;
            gear.set_locked(item, true);
            Ok(())
        }),
        (GearPlace::Pack, true) => world.change_companion_gear(place, who, |gear| {
            let mut off = gear.hand_over(item).ok_or(CompanionRefusal::CantWear)?;
            off.set_locked(false);
            let into = gear.give(off, StackLimits::default(), &mut new_id);
            into.map_err(|_| CompanionRefusal::NoRoomThere)
        }),
        _ => return Ok(()),
    };
    done.unwrap_or(Err(CompanionRefusal::NotInRoom))
}

/// Taken from it to the client or the chest: what it was worth.
fn take(
    client: &mut Client,
    world: &mut ServerWorld,
    (place, gear): Theirs,
    (who, item): (Id, Id),
    (to, pet): (GearPlace, bool),
) -> Result<u64, CompanionRefusal> {
    let found = gear.find(item).ok_or(CompanionRefusal::NotYours)?;
    if found.holds_quest_item() {
        return Err(CompanionRefusal::NotYours);
    }
    let worth = copper_worth(found);
    let companion = companion_of(client, who)?;
    if !pet && !may_take(companion.0, 0, worth, companion.1) {
        return Err(CompanionRefusal::TooUnhappy);
    }
    // Into the chest: there must be room first.
    let chest = match to {
        GearPlace::Chest(at) => Some(own_chest(client, world, at)?),
        _ => None,
    };
    if let Some((_, stored)) = &chest
        && stored.clone().put(found.clone()).is_err()
    {
        return Err(CompanionRefusal::NoRoomThere);
    }
    let taken = world.change_companion_gear(place, who, |gear| {
        let mut taken = gear.hand_over(item).ok_or(CompanionRefusal::NotYours)?;
        taken.set_locked(false);
        Ok::<_, CompanionRefusal>(taken)
    });
    let mut taken = taken.unwrap_or(Err(CompanionRefusal::NotInRoom))?;
    match (to, chest) {
        (_, Some((here, mut stored))) => {
            lay_down_held(&mut taken);
            let _ = stored.put(taken);
            keep_held(world, here.key, Held::Store(stored));
        }
        (GearPlace::Carried(spot), None) => into_carried(client, world, taken, spot),
        _ => give(client, world, taken),
    }
    Ok(worth)
}

/// Given to it from the client or the chest, into its pack or worn: what it
/// was worth.
fn give_them(
    client: &mut Client,
    world: &mut ServerWorld,
    (place, gear): Theirs,
    (who, item): (Id, Id),
    (from, to): (GearPlace, GearPlace),
) -> Result<u64, CompanionRefusal> {
    let chest = match from {
        GearPlace::Chest(at) => Some(own_chest(client, world, at)?),
        _ => None,
    };
    let given = match &chest {
        Some((_, stored)) => stored.items().find(|one| one.id == item).cloned(),
        None => client.inventory.find(item).cloned(),
    };
    let given = given.ok_or(CompanionRefusal::NotYours)?;
    if given.holds_quest_item() {
        return Err(CompanionRefusal::NotYours);
    }
    // Tried on a copy first, so nothing leaves the client for nothing.
    let wear = to == GearPlace::Worn;
    put_on(&mut gear.clone(), given.clone(), wear)?;
    let worth = copper_worth(&given);
    let given = match chest {
        Some((here, mut stored)) => {
            let mut taken = stored.take(item).ok_or(CompanionRefusal::NotYours)?;
            let celsius = world.habitat_at(client.world_position()).celsius;
            take_up_held(&mut taken, celsius);
            keep_held(world, here.key, Held::Store(stored));
            taken
        }
        None => from_carried(client, world, item)?,
    };
    let done = world.change_companion_gear(place, who, |gear| put_on(gear, given.clone(), wear));
    if !matches!(done, Some(Ok(()))) {
        // It changed under us: back to the client, wherever it fits.
        give(client, world, given);
        return Err(CompanionRefusal::NoRoomThere);
    }
    Ok(worth)
}

/// The client's companion `who`'s morale and the wage its gifts go by.
fn companion_of(
    client: &Client,
    who: Id,
) -> Result<(shared::companion::Morale, u32), CompanionRefusal> {
    let kept = client.companions.kept.iter();
    let companion = kept
        .map(|kept| &kept.save.companion)
        .find(|one| one.id == who);
    let companion = companion.ok_or(CompanionRefusal::NotYours)?;
    Ok((companion.morale, companion.gift_wage()))
}

/// Its gear saved and its morale moved by `worth` copper given (or taken,
/// below 0).
fn settle(client: &mut Client, world: &mut ServerWorld, place: (SiteId, u32), who: Id, worth: i64) {
    let gear = world.take_gear_change(place, who);
    let kept = client.companions.kept.iter_mut();
    let Some(kept) = kept.into_iter().find(|kept| kept.save.companion.id == who) else {
        return;
    };
    if let Some(gear) = gear {
        kept.save.gear = Some(gear);
    }
    let companion = &mut kept.save.companion;
    let wage = companion.gift_wage();
    let (given, taken) = (worth.max(0) as u64, (-worth).max(0) as u64);
    companion.morale = after_trade(companion.morale, given, taken, wage);
    client.unsaved = true;
    bevy::log::info!(
        "{} changed companion {who:?}'s things: gave {given} copper's worth, took {taken}",
        client.in_log()
    );
}
