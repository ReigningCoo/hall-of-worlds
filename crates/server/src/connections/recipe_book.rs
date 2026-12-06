//! The recipe book (`ClientMessage::Recipe`, recipes plan PR 3): a scroll
//! carried or lying in reach read into it and used up (`RecipeBook::read`),
//! told back as `RecipeInserted` for the client to open; a recipe taken out
//! (`RecipeBook::remove`), a learnt one read from a scroll giving the scroll
//! back, carried or at the feet; a recipe marked a favourite or not
//! (`RecipeBook::set_favourite`); an alchemy formula written in under a
//! name (`RecipeBook::write`, crafting panels plan PR 6), any the rules
//! accept (`Formula::check`); a draft written in for an item craft
//! (`RecipeBook::write_draft`, crafting foundations PR 3). Answered with `Inventory` and `Sheet`,
//! refusals only logged (the client checks the same rules first).

use bevy::prelude::*;
use shared::alchemy::{AlchemySkills, Formula};
use shared::craft::Draft;
use shared::energy::handling_cost;
use shared::id::Id;
use shared::protocol::{RecipeAsk, ServerMessage};
use shared::recipe::{Craft, Entry, RECIPE_GRAMS, fitting_name, new_item};

use super::Client;
use super::give::give;
use crate::ServerWorld;
use crate::ids::new_id;

/// Answers a `RecipeAsk` in its turn: whether the client is still there, and
/// what it cost (handling a scroll; nothing for a favourite or a formula
/// written), nothing if
/// refused.
pub(super) fn answer(client: &mut Client, world: &mut ServerWorld, ask: RecipeAsk) -> (bool, u32) {
    let done = match &ask {
        RecipeAsk::Insert { item } => inserted(client, world, *item),
        RecipeAsk::Remove(entry) => removed(client, world, entry).map(|()| None),
        RecipeAsk::Favourite { entry, favourite } => {
            let marked = client.sheet.book.set_favourite(entry, *favourite);
            marked.then_some(None).ok_or("not in the book")
        }
        RecipeAsk::Write { formula, name } => written(client, world, formula, name).map(|()| None),
        RecipeAsk::WriteDraft { craft, draft, name } => {
            drafted(client, *craft, draft, name).map(|()| None)
        }
    };
    let handled = matches!(ask, RecipeAsk::Insert { .. } | RecipeAsk::Remove(_));
    let tick = world.action_clock.ticks();
    let (read, cost) = match done {
        Ok(read) => (
            read,
            if handled {
                handling_cost(RECIPE_GRAMS)
            } else {
                0
            },
        ),
        Err(why) => {
            warn!("{} refused {ask:?}: {why}", client.in_log());
            (None, 0)
        }
    };
    client.unsaved = true;
    client.ground_told.again = true;
    if let Some(shared::recipe::Entry::Learnt { dish, .. }) = &read {
        crate::quests::tutorial::deed(client, shared::tutorial::Deed::ReadRecipe(dish.clone()));
    }
    let mut told = client.send_inventory() && client.send_sheet(tick);
    if let Some(entry) = read {
        told = told && client.link.send(&ServerMessage::RecipeInserted(entry));
    }
    (told, cost)
}

/// Reads one scroll off the stack `item` into the book, using it up: the
/// recipe now in the book.
fn inserted(
    client: &mut Client,
    world: &mut ServerWorld,
    item: Id,
) -> Result<Option<Entry>, &'static str> {
    let carried = client.inventory.find(item).is_some();
    let scroll = match carried {
        true => client.inventory.find(item).map(|found| found.top().clone()),
        false => crate::ground::food_lying(client, world, item),
    };
    let scroll = scroll.ok_or("no such scroll in reach")?;
    let mut book = client.sheet.book.clone();
    book.read(&scroll).map_err(|why| match why {
        shared::recipe::Refused::NotAScroll => "not a recipe scroll",
        shared::recipe::Refused::Unknown => "its dish has no recipe",
        shared::recipe::Refused::Known => "already in the book",
    })?;
    match carried {
        true => take_carried(client, item)?,
        false => crate::ground::take_one_lying(client, world, item).map(|_| ())?,
    }
    client.sheet.book = book;
    Ok(client.sheet.book.iter().next().cloned())
}

/// Uses up the top one of a carried stack of scrolls.
fn take_carried(client: &mut Client, item: Id) -> Result<(), &'static str> {
    let found = client.inventory.find(item).ok_or("it isn't carried")?;
    if found.holds_quest_item() || client.inventory.is_worn(item) {
        return Err("it can't be read from there");
    }
    let taken = client.inventory.take_one(item, &mut new_id);
    taken.map(|_| ()).ok_or("it can't be taken from there")
}

/// Writes `formula` into the book under `name`, if the rules accept it and
/// the name fits.
fn written(
    client: &mut Client,
    world: &ServerWorld,
    formula: &Formula,
    name: &str,
) -> Result<(), &'static str> {
    let name = fitting_name(name).ok_or("not a name a recipe may have")?;
    let skills = AlchemySkills::of(&client.sheet.skills);
    (formula.check(&world.herbs, skills)).map_err(|_| "the rules refuse that formula")?;
    client.sheet.book.write(formula.clone(), name);
    Ok(())
}

/// Writes `draft` into the book for `craft` under `name`, if the craft
/// takes drafts, the draft fits its kind and the name fits (crafting
/// foundations PR 3). Anyone may draft anything: skill counts on use.
fn drafted(
    client: &mut Client,
    craft: Craft,
    draft: &Draft,
    name: &str,
) -> Result<(), &'static str> {
    if !craft.takes_drafts() {
        return Err("that craft keeps no drafts");
    }
    if !draft.fits() {
        return Err("that draft asks for options its kind doesn't take");
    }
    let name = fitting_name(name).ok_or("not a name a draft may have")?;
    client.sheet.book.write_draft(craft, *draft, name);
    Ok(())
}

/// Takes `entry` out of the book, giving back the scroll it was read from.
fn removed(
    client: &mut Client,
    world: &mut ServerWorld,
    entry: &Entry,
) -> Result<(), &'static str> {
    let removed = client.sheet.book.remove(entry).ok_or("not in the book")?;
    if let Some(form) = removed.scroll {
        give(
            client,
            world,
            new_item(form, 1, new_id(), Some(world.made_now())),
        );
    }
    Ok(())
}
