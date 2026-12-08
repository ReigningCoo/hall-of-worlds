//! A player raising their guard (`Ability::Defend`, everyone; shields plan
//! PR 5): the raised guard and the recharge laid on as effects at once
//! (`combat::defend`), and an action's energy spent. Refused while it still
//! recharges.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::combat::{DEFEND_COST, Wielded, defend, recharging};
use shared::protocol::ServerMessage;

use super::Client;
use crate::ServerWorld;
use crate::combat::ticks_for;

/// Raises the guard, if Defend has recharged: whether the client is still
/// there, and what it cost.
pub(super) fn start_defend(client: &mut Client, world: &ServerWorld) -> (bool, u32) {
    let tick = world.action_clock.ticks();
    if recharging(&client.sheet.effects.0, tick) {
        debug!("Not starting Defend: still recharging");
        return (true, 0);
    }
    let held = Wielded::of(&client.inventory).shield;
    let kind = client.inventory.creature;
    let (sheet, situation) = client.sheet_and_situation();
    sheet.change_effects(situation, tick, |effects| {
        for effect in defend(tick, held.as_ref(), kind) {
            effects.add(effect);
        }
    });
    client.refresh_attributes(tick);
    client.unsaved = true;
    let stayed = client.send_sheet(tick)
        && client.tell_started(&ServerMessage::AbilityStarted {
            who: None,
            ability: Ability::Defend,
            target: None,
            lands_in: 0,
            ready_in: ticks_for(DEFEND_COST, client.speed) as u32,
        });
    (stayed, DEFEND_COST)
}
