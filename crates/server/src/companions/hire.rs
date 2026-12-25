//! Hiring from a town Inn's or Tavern's board (companions plan PR 10,
//! `QuestAsk::Hire`): from beside its door, someone on today's board not yet
//! hired, within the hireling limit and group slots (or with a bed free at
//! The Way Inn), the first day's wage at the share agreed paid at once from
//! coins carried. They become a hireling companion (`give`), gone from that
//! board for everyone today.

use shared::companion::board::SHARES;
use shared::companion::{CompanionKind, CompanionRefusal, Hire};
use shared::id::Id;
use shared::item::PayRefused;
use shared::protocol::{QuestNews, ServerMessage};

use super::give::{Rolled, give};
use super::tell::tell_changed;
use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::beside_giver;

/// Hires the one asked for, in a group of `size` at most: answered with
/// `Hired`, or `HireRefused` and why. `false` if the client has gone.
pub(crate) fn hire(client: &mut Client, world: &mut ServerWorld, hire: Hire, size: u8) -> bool {
    let building = hire.building;
    let news = match hired(client, world, hire, size) {
        Ok(who) => {
            bevy::log::info!("{} hired {who:?}", client.in_log());
            if !client.send_inventory() {
                return false;
            }
            QuestNews::Hired { building, who }
        }
        Err(why) => QuestNews::HireRefused { building, why },
    };
    client.link.send(&ServerMessage::Quest(news))
}

/// Pays and makes the hireling theirs, or why not (nothing changed).
fn hired(
    client: &mut Client,
    world: &mut ServerWorld,
    hire: Hire,
    size: u8,
) -> Result<Id, CompanionRefusal> {
    let Hire { town, building, .. } = hire;
    if !beside_giver(client, world, town, building) {
        return Err(CompanionRefusal::NotAtBoard);
    }
    take_on(client, world, hire, size)
}

/// `hired` once they are known to be beside the door.
pub(super) fn take_on(
    client: &mut Client,
    world: &mut ServerWorld,
    hire: Hire,
    size: u8,
) -> Result<Id, CompanionRefusal> {
    let Hire {
        town,
        building,
        day,
        slot,
        share,
    } = hire;
    if !SHARES.contains(&share) {
        return Err(CompanionRefusal::NotAtBoard);
    }
    let board = crate::quests::board_today(world, town, building);
    let board = board.ok_or(CompanionRefusal::NotAtBoard)?;
    // Chosen from another day's board, whose people have gone.
    if board.day != day {
        return Err(CompanionRefusal::HirelingGone);
    }
    let found = board
        .hirelings
        .iter()
        .find(|hireling| hireling.slot == slot);
    let hireling = found.ok_or(CompanionRefusal::HirelingGone)?.clone();
    let pay = hireling.pay(share);
    // Tried on a copy, before they join: paying may be refused half done.
    let mut inventory = client.inventory.clone();
    let made_at = Some(world.made_now());
    let wage = u64::from(pay.wage);
    let paid = inventory.pay_coins(wage, world.stacks, made_at, &mut crate::ids::new_id);
    paid.map_err(|refused| match refused {
        PayRefused::NotEnough => CompanionRefusal::TooDear { wage: pay.wage },
        PayRefused::NoRoom => CompanionRefusal::NoRoomForChange,
    })?;
    let rolled = Rolled {
        quality: hireling.quality,
        ..Rolled::new(hireling.kind, hireling.seed)
    };
    let name = hireling.given.clone();
    let who = give(
        client,
        world,
        (rolled, CompanionKind::Hireling, name),
        Some(size),
    )?;
    client.inventory = inventory;
    client.unsaved = true;
    crate::quests::note_hired(world, town, building, (board.day, slot));
    let kept = client.companions.kept.iter_mut();
    if let Some(kept) = kept.into_iter().find(|kept| kept.save.companion.id == who) {
        kept.save.companion.pay = pay;
        kept.save.companion.job = Some(hireling.job);
        let save = kept.save.clone();
        if !tell_changed(client, world, &save) {
            bevy::log::debug!("{} went while hiring", client.in_log());
        }
    }
    Ok(who)
}

#[cfg(test)]
mod tests;
