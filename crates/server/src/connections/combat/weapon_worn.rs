//! A player's blow wears the weapon that struck by the hardest thing it met
//! (durability plan PR 3).

use shared::combat::{Met, Swing, Wielded};

use crate::connections::Client;

/// After `client`'s `swing` landed, meeting `met`: whether their inventory
/// changed.
pub(super) fn after_blow(client: &mut Client, swing: &Swing, met: &Met) -> bool {
    let weapon = Wielded::item_of(&client.inventory, swing.off_hand);
    let owed = &mut client.activity.wear_owed;
    weapon.is_some_and(|weapon| client.inventory.wear_striker(owed, weapon, met))
}
