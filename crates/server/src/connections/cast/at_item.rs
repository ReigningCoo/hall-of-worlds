//! A spell cast at an item (`SpellbookAsk::CastAtItem`, FAB menu on items
//! PR 2, owner 2026-12-17): a spell in the book with an Identify step, at an
//! item carried, worn or lying in a bag in reach. Queued as any cast, aimed
//! at the caster: its wheres are passed over (`resolve.rs`), its Identify
//! finds out (Conceal hides again) whether that item alone is magical and
//! blessed or cursed (`item::Known`), and its other effects land on the
//! caster as with Self. An item gone by then takes nothing and practises
//! nothing.

use shared::id::Id;
use shared::spell::{Spell, SpellKey, has_identify};

use super::super::Client;
use super::Asked;
use super::caster::Caster;
use crate::ServerWorld;

/// Queues the spell as `Cast` would, kept with the item it goes at. Always
/// stays.
pub(in crate::connections) fn ask_cast_at_item(
    client: &mut Client,
    spell: SpellKey,
    item: Id,
) -> bool {
    let stayed = super::ask_cast(client, Asked::Book(spell), None);
    if matches!(client.casting.asked, Some(Asked::Book(key)) if key == spell) {
        client.casting.item = Some(item);
    }
    stayed
}

/// Why the spell can't go at `item`: it has no Identify, or the item isn't
/// carried, worn or lying in reach.
pub(super) fn refused(
    client: &Client,
    world: &mut ServerWorld,
    spell: &Spell,
    item: Id,
) -> Option<&'static str> {
    if !has_identify(spell) {
        Some("it has no Identify to cast at an item")
    } else if !reached(client, world, item) {
        Some("the item isn't carried, worn or in reach")
    } else {
        None
    }
}

/// Whether `item` is carried or worn (not in the bin), or lies in reach.
fn reached(client: &Client, world: &mut ServerWorld, item: Id) -> bool {
    let inventory = &client.inventory;
    (inventory.find(item).is_some() && !inventory.in_bin(item))
        || crate::ground::lying_stack(client, world, item).is_ok()
}

/// Identify (`reveal`) or Conceal landing on the caster's `item`: told with
/// the inventory if carried or worn, with the ground bags in reach if lying
/// there. Whether anything was found out or hidden.
pub(super) fn identify_item(
    clients: &mut [Client],
    caster: &Caster,
    world: &mut ServerWorld,
    item: Id,
    reveal: bool,
) -> bool {
    let Some(client) = caster.player().and_then(|i| clients.get_mut(i)) else {
        return false;
    };
    if let Some(changed) = client.inventory.know(item, reveal) {
        if changed {
            client.unsaved = true;
            client.send_inventory();
        }
        return changed;
    }
    let Ok(mut lying) = crate::ground::lying_stack(client, world, item) else {
        return false;
    };
    if !lying.know(reveal) {
        return false;
    }
    crate::ground::replace_lying(client, world, lying);
    client.ground_told.again = true;
    true
}
