//! A player drawing a weapon from a holder hung at the belt, or putting one
//! back (`Ability::DrawWeapon`, leatherwork plan PR 2): `shared::sheath`'s
//! rule on a copy of what they carry, kept only if their Strength allows it,
//! and its quick cost spent.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::protocol::ServerMessage;

use crate::ServerWorld;
use crate::combat::ticks_for;
use crate::connections::Client;

/// Draws (and puts back) by the shared rule: whether the client is still
/// there, and what it cost.
pub(super) fn start_draw(client: &mut Client, world: &ServerWorld) -> (bool, u32) {
    let tick = world.action_clock.ticks();
    let mut after = client.inventory.clone();
    let drawn = match after.draw_weapon(client.god_mode, world.stacks) {
        Ok(drawn) => drawn,
        Err(why) => {
            debug!("{} drew nothing: {why:?}", client.in_log());
            return (client.send_inventory(), 0);
        }
    };
    if client.strength_allows(&after, &client.sheet, tick).is_err() {
        warn!(
            "{} refused drawing a weapon: its Strength is needed",
            client.in_log()
        );
        return (client.send_inventory(), 0);
    }
    client.inventory = after;
    client.unsaved = true;
    if let Some(weapon) = drawn.drawn {
        client.inventory.magic_found_out(weapon);
    }
    client.update_speed(tick);
    let stayed = client.send_inventory()
        && client.tell_started(&ServerMessage::AbilityStarted {
            who: None,
            ability: Ability::DrawWeapon,
            target: None,
            lands_in: 0,
            ready_in: ticks_for(drawn.cost, client.speed) as u32,
        });
    (stayed, drawn.cost)
}
