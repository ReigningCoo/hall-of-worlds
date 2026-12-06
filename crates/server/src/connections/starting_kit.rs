//! What a new character carries from the start besides clothes: a gold coin
//! to trade with, for testing (trading plan; to be lowered to a real starting
//! amount later). The lantern and two bottles of oil they once had are gone
//! (tutorial plan PR 2, owner 2026-12-06): Garrick's "A Little Light" gives
//! them a Light spell instead, and the room chest has candles.

use shared::item::{Inventory, MadeAt, StackLimits, coin_items};

/// The coins a new character starts with, in copper: one gold coin.
pub(super) const STARTING_COPPER: u64 = 10_000;

/// Gives a new character `STARTING_COPPER` in coins, into the first room
/// they have; anything without room is left out (a new character's own grid
/// always has room).
pub(super) fn give_starting_kit(inventory: &mut Inventory, made_at: MadeAt, limits: StackLimits) {
    let kit = coin_items(
        STARTING_COPPER,
        limits.most,
        Some(made_at),
        &mut crate::ids::new_id,
    );
    for item in kit {
        if let Err(item) = inventory.give(item, limits, &mut crate::ids::new_id) {
            bevy::log::warn!("No room for a new character's {:?}", item.kind);
        }
    }
}

#[cfg(test)]
mod tests;
