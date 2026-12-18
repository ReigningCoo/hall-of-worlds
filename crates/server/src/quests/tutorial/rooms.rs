//! Buying a larger own room at The Way Inn (`InnAsk::BuyRoom`, companions
//! plan PR 6; one room at a time since 2026-12-17): from Garrick or a
//! barkeep within reach, paid in coins carried (`shared::inn::room_price`),
//! kept with the character (`InnState::tiers`). The smaller room is given
//! up, its things moving into the new one (`sites::inn::moved_in`); its
//! door stands open for them alone (`sites::inn`'s `tiers.rs`), and its bed
//! keeps a companion. Never bought while standing in an own room, nor when
//! companions kept at the inn would have no bed in it.

use shared::inn::{RoomRefusal, own_rooms, room_price, sells_rooms};
use shared::mob::Occupation;
use shared::protocol::InnNews;

use super::news::tell;
use super::talk::beside;
use crate::ServerWorld;
use crate::connections::Client;

/// Buys the room of `tier`, if it can be: answered with the rooms had, or
/// why not. `false` if the client has gone.
pub(super) fn buy_room(client: &mut Client, world: &mut ServerWorld, tier: u8) -> bool {
    let given_up = client.inn.tiers;
    match bought(client, world, tier) {
        Ok(()) => {
            bevy::log::info!("{} bought room tier {tier}", client.in_log());
            client.unsaved = true;
            client.update_speed(world.action_clock.ticks());
            crate::sites::moved_in(client, world, given_up)
                && client.send_inventory()
                && tell(client, InnNews::Rooms(client.inn.tiers))
        }
        Err(why) => tell(client, InnNews::RoomRefused { tier, why }),
    }
}

/// Pays for the room and makes it theirs, or why not (nothing changed).
fn bought(client: &mut Client, world: &ServerWorld, tier: u8) -> Result<(), RoomRefusal> {
    let price = room_price(tier).ok_or(RoomRefusal::NotForSale)?;
    let had = client.inn.tiers.current();
    if tier == had {
        return Err(RoomRefusal::Had);
    }
    if tier < had {
        return Err(RoomRefusal::Smaller);
    }
    if crate::sites::in_own_room(client) {
        return Err(RoomRefusal::StandingInRoom);
    }
    let sellers = [Occupation::Innkeeper, Occupation::Barkeep];
    if !sellers
        .into_iter()
        .any(|seller| sells_rooms(seller) && beside(client, world, seller))
    {
        return Err(RoomRefusal::NobodyHere);
    }
    let room = own_rooms().into_iter().find(|room| room.tier == tier);
    let pieces = room.map(|room| room.furniture()).unwrap_or_default();
    if !crate::companions::kept_fit(client, &pieces) {
        return Err(RoomRefusal::NoBedFor);
    }
    // Tried on a copy: paying may be refused half done.
    let mut inventory = client.inventory.clone();
    let made_at = Some(world.made_now());
    let paid = inventory.pay_coins(price, world.stacks, made_at, &mut crate::ids::new_id);
    paid.map_err(|refused| match refused {
        shared::item::PayRefused::NotEnough => RoomRefusal::TooDear,
        shared::item::PayRefused::NoRoom => RoomRefusal::NoRoomForChange,
    })?;
    client.inventory = inventory;
    client.inn.tiers = client.inn.tiers.with(tier);
    Ok(())
}

#[cfg(test)]
mod tests;
