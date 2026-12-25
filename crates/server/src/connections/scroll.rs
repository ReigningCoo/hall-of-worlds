//! Spell scrolls (`SpellbookAsk::Scribe` and `Learn`, companions' home plan
//! PR 6, `shared::spell_scroll`): a spell in the book written onto a scroll
//! with carried Parchment and Ink for its Mana, the scroll given carried or
//! at the feet; a scroll carried or lying in reach learnt into the book and
//! used up (a known one kept). Answered with `Inventory` and `Vitals`, and
//! `Sheet` if it was done, refusals only logged (the client checks the same rules first).

use bevy::prelude::*;
use shared::craft::{MaterialUse, Taken, take_material};
use shared::energy::handling_cost;
use shared::id::Id;
use shared::protocol::SpellbookAsk;
use shared::spell::{SpellKey, check, spell_cost};
use shared::spell_scroll::{
    PARCHMENT_GRAMS, SCROLL_GRAMS, ScribeRefused, SpellScrollForm, ink_after, new_item,
};
use shared::vitals::Vital;

use super::Client;
use super::give::give;
use crate::ServerWorld;
use crate::ids::new_id;

/// Whether an ask is about scrolls: queued as an action, as reading a recipe is.
pub(super) fn is_scroll(ask: &SpellbookAsk) -> bool {
    matches!(
        ask,
        SpellbookAsk::Scribe { .. } | SpellbookAsk::Learn { .. }
    )
}

/// Answers a scroll ask in its turn: whether the client is still there, and
/// what it cost (handling a scroll), nothing if refused.
pub(super) fn answer(
    client: &mut Client,
    world: &mut ServerWorld,
    ask: SpellbookAsk,
) -> (bool, u32) {
    let tick = world.action_clock.ticks();
    let done = match ask {
        SpellbookAsk::Scribe { spell } => scribe(client, world, spell, tick),
        SpellbookAsk::Learn { item } => learn(client, world, item),
        _ => return (true, 0),
    };
    let changed = done.is_ok();
    let cost = match done {
        Ok(()) => {
            client.unsaved = true;
            handling_cost(SCROLL_GRAMS)
        }
        Err(why) => {
            warn!("{} had a spell scroll refused: {why}", client.in_log());
            0
        }
    };
    client.ground_told.again = true;
    let told = client.send_inventory() && (!changed || client.send_sheet(tick));
    client.send_vitals(tick);
    (told, cost)
}

/// Writes the book's spell `key` onto a new scroll.
fn scribe(
    client: &mut Client,
    world: &mut ServerWorld,
    key: SpellKey,
    tick: u64,
) -> Result<(), &'static str> {
    let book = &client.sheet.spellbook;
    let spell = book.by_key(key).ok_or(ScribeRefused::NotInBook.words())?;
    let spell = spell.spell.clone();
    let skills = Some(&client.sheet.skills);
    check(&spell, skills).map_err(|_| ScribeRefused::CantCast.words())?;
    let supplies = client
        .inventory
        .scroll_supplies()
        .map_err(ScribeRefused::words)?;
    let cost = spell_cost(&spell, skills);
    let limits = client.limits(tick);
    if client.sheet.vitals.at(Vital::Mana, limits, tick) < cost {
        return Err(ScribeRefused::NoMana.words());
    }
    let ink = client.inventory.take_one(supplies.ink, &mut new_id);
    let mut ink = ink.ok_or("the ink can't be taken from there")?;
    let parchment = client.inventory.find(supplies.parchment).cloned();
    let parchment = parchment.ok_or("no parchment")?;
    if !take_parchment(client, &parchment) {
        give(client, world, ink);
        return Err("the parchment can't be taken from there");
    }
    let played = client.activity.played;
    client.sheet.vitals.spend_mana(cost, limits, tick, played);
    let left = ink.ink_left().unwrap_or(1);
    let made = ink.quality;
    let inns = ink.makes_inns();
    ink.refill_bottle(ink_after(left));
    if ink.bottle().is_some_and(|bottle| !bottle.is_empty()) {
        ink.quality = made;
    }
    give(client, world, ink);
    let mut scroll = new_item(
        SpellScrollForm { spell },
        1,
        new_id(),
        Some(world.made_now()),
    );
    if inns {
        scroll.made_from_inns();
    }
    give(client, world, scroll);
    Ok(())
}

/// Takes a scroll's Parchment off the carried piece, keeping the rest.
fn take_parchment(client: &mut Client, piece: &shared::item::Item) -> bool {
    let mut left = piece.clone();
    let used = MaterialUse {
        grams: PARCHMENT_GRAMS,
        waste_percent: 0,
    };
    match take_material(&mut left, used, new_id()) {
        Some(Taken::Whole) => client.inventory.take_one(piece.id, &mut new_id).is_some(),
        Some(Taken::Cut(_)) => client.inventory.replace_carried(left),
        None => false,
    }
}

/// Learns the spell on one scroll off the stack `item`, using it up.
fn learn(client: &mut Client, world: &mut ServerWorld, item: Id) -> Result<(), &'static str> {
    let carried = client.inventory.find(item).is_some();
    let scroll = match carried {
        true => client.inventory.find(item).map(|found| found.top().clone()),
        false => crate::ground::food_lying(client, world, item),
    };
    let scroll = scroll.ok_or("no such scroll in reach")?;
    let mut book = client.sheet.spellbook.clone();
    book.learn_scroll(&scroll).map_err(|why| why.words())?;
    match carried {
        true => {
            let found = client.inventory.find(item).ok_or("it isn't carried")?;
            if found.holds_quest_item() || client.inventory.is_worn(item) {
                return Err("it can't be read from there");
            }
            let taken = client.inventory.take_one(item, &mut new_id);
            taken.ok_or("it can't be taken from there")?;
        }
        false => {
            crate::ground::take_one_lying(client, world, item)?;
        }
    }
    client.sheet.spellbook = book;
    Ok(())
}
