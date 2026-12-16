//! Pets bought in towns (companions plan PR 7): a pet for sale
//! (`shared::pet`, an inn's stable) completes into a companion, never into
//! the buyer's inventory. Checked first for all of them together, so a trade
//! either takes every pet bought or none.

use shared::companion::{CompanionKind, may_own};
use shared::item::Item;

use super::give::{Rolled, give};
use super::inn::{counted, keeping, may_come_with};
use crate::ServerWorld;
use crate::connections::Client;

/// Whether `count` more pets may be owned by the client, in a group of
/// `size` at most: each with them while there is room, then each in a free
/// basket at the inn.
pub(crate) fn pets_fit(client: &Client, world: &ServerWorld, count: usize, size: u8) -> bool {
    let keeping = keeping(client, world);
    let (mut with_you, mut kept) = counted(client);
    for _ in 0..count {
        let brought = may_come_with(client, CompanionKind::Pet, with_you, size);
        match may_own(CompanionKind::Pet, brought, kept, keeping) {
            Ok(true) => with_you.pets += 1,
            Ok(false) => kept.pets += 1,
            Err(_) => return false,
        }
    }
    true
}

/// Makes each pet bought the client's companion, with the name it was sold
/// with (theirs to change), its body rolled as it was in the stock.
pub(crate) fn take_pets(client: &mut Client, world: &ServerWorld, pets: Vec<Item>, size: u8) {
    for item in pets {
        let Some(pet) = item.pet() else {
            continue;
        };
        let rolled = Rolled {
            creature: pet.creature,
            seed: pet.seed,
        };
        let given = give(
            client,
            world,
            (rolled, CompanionKind::Pet, pet.name.clone()),
            Some(size),
        );
        if let Err(why) = given {
            bevy::log::warn!("{} lost a pet bought: {why:?}", client.in_log());
        }
    }
}
