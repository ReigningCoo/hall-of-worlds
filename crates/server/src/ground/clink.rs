//! The clink of taking something from a heap of coins (dragons plan PR 4),
//! for whoever sleeps on it to hear: quieter sneaking, by the Sneaking skill,
//! as footsteps are (`shared::noise::Noise::coins`).

use shared::ground::Load;
use shared::id::Id;
use shared::noise::{Footsteps, Noise};
use shared::spot::Spot;

use super::bags::bag_of;
use crate::ServerWorld;
use crate::connections::Client;

/// The heap of coins in the player's reach `item` lies in, if it is in one.
pub(super) fn heap_of(client: &Client, world: &ServerWorld, item: Id) -> Option<Spot> {
    let (at, lying) = bag_of(client, world, item)?;
    (Load::of(lying) == Load::Coins).then_some(at)
}

/// The player took something from the heap at `at`: everyone near may hear.
pub(super) fn clinked(client: &Client, world: &mut ServerWorld, at: Spot) {
    let Some(visit) = client.visit.as_ref() else {
        return;
    };
    let hands = Footsteps::of(
        client.sneaking(),
        client.searching(),
        &client.sheet.skills,
        &client.inventory.worn,
    );
    let by = client.entity_id();
    let sneaker = hands.sneaking.then_some(by);
    // Where the taker is, as a heap in the wilderness may be counted from the
    // planet's other side.
    let at = visit.near_side(at);
    crate::entities::make_noise_by(
        world,
        visit.population(),
        Noise::coins(at, hands),
        (by, sneaker),
    );
}

#[cfg(test)]
mod tests;
