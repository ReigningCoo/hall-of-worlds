//! The recipe book (`ClientMessage::Recipe`, recipes plan PR 3): a scroll
//! carried or lying in reach read into it and used up (`RecipeBook::read`),
//! told back as `RecipeNews::Inserted` for the client to open; a recipe taken out
//! (`RecipeBook::remove`), a learnt one read from a scroll giving the scroll
//! back, carried or at the feet; a recipe marked a favourite or not
//! (`RecipeBook::set_favourite`); an alchemy formula written in under a
//! name (`RecipeBook::write`, crafting panels plan PR 6), any the rules
//! accept (`Formula::check`); a draft written in for an item craft
//! (`RecipeBook::write_draft`, crafting foundations PR 3). A scroll read or
//! a recipe taken out is answered with `Inventory` and `Sheet`; a mark or a
//! writing with that entry alone, and a refusal with why (`RecipeNews`): the
//! whole book is never sent back for a small ask.

use bevy::prelude::*;
use shared::alchemy::{AlchemySkills, Formula};
use shared::craft::Draft;
use shared::energy::handling_cost;
use shared::id::Id;
use shared::protocol::{RecipeAsk, RecipeNews, RecipeRefused, ServerMessage};
use shared::recipe::{Craft, Entry, FavouriteRefused, RECIPE_GRAMS, fitting_name, new_item};

use super::Client;
use super::give::give;
use crate::ServerWorld;
use crate::ids::new_id;

/// Answers a `RecipeAsk` in its turn: whether the client is still there, and
/// what it cost (handling a scroll; nothing for a favourite or a formula
/// written), nothing if refused.
pub(super) fn answer(client: &mut Client, world: &mut ServerWorld, ask: RecipeAsk) -> (bool, u32) {
    let reads = matches!(ask, RecipeAsk::Insert { .. });
    let done = match &ask {
        RecipeAsk::Insert { item } => inserted(client, world, *item).map(Some),
        RecipeAsk::Remove(entry) => removed(client, world, entry).map(|()| None),
        RecipeAsk::Favourite { entry, favourite } => {
            marked(client, entry, *favourite).map(|entry| Some(RecipeNews::Marked(entry)))
        }
        RecipeAsk::Write { formula, name } => written(client, world, formula, name).map(Some),
        RecipeAsk::WriteDraft { craft, draft, name } => {
            drafted(client, *craft, draft, name).map(Some)
        }
    };
    let news = match done {
        Ok(news) => news,
        Err(why) => {
            warn!(
                "{} refused a change to the recipe book: {why:?}",
                client.in_log()
            );
            // The client took the scroll off its stack at once: put it back.
            client.ground_told.again |= reads;
            let told = !reads || client.send_inventory();
            let refused = ServerMessage::Recipe(RecipeNews::Refused(why));
            return (told && client.link.send(&refused), 0);
        }
    };
    client.unsaved = true;
    let handled = reads || matches!(ask, RecipeAsk::Remove(_));
    let mut told = true;
    if handled {
        client.ground_told.again = true;
        told = client.send_inventory() && client.send_sheet(world.action_clock.ticks());
    }
    if let Some(news) = news {
        told = told && client.link.send(&ServerMessage::Recipe(news));
    }
    (
        told,
        if handled {
            handling_cost(RECIPE_GRAMS)
        } else {
            0
        },
    )
}

/// Reads one scroll off the stack `item` into the book, using it up: the
/// recipe now in the book.
fn inserted(
    client: &mut Client,
    world: &mut ServerWorld,
    item: Id,
) -> Result<RecipeNews, RecipeRefused> {
    let carried = client.inventory.find(item).is_some();
    let scroll = match carried {
        true => client.inventory.find(item).map(|found| found.top().clone()),
        false => crate::ground::food_lying(client, world, item),
    };
    let scroll = scroll.ok_or(RecipeRefused::Scroll)?;
    let mut book = client.sheet.book.clone();
    book.read(&scroll).map_err(|why| match why {
        shared::recipe::Refused::NotAScroll | shared::recipe::Refused::Unknown => {
            RecipeRefused::Scroll
        }
        shared::recipe::Refused::Known => RecipeRefused::Known,
    })?;
    match carried {
        true => take_carried(client, item)?,
        false => crate::ground::take_one_lying(client, world, item)
            .map(|_| ())
            .map_err(|_| RecipeRefused::Scroll)?,
    }
    client.sheet.book = book;
    let entry = client.sheet.book.iter().next().cloned();
    let entry = entry.ok_or(RecipeRefused::Scroll)?;
    if let Entry::Learnt { dish, .. } = &entry {
        crate::quests::tutorial::deed(client, shared::tutorial::Deed::ReadRecipe(dish.clone()));
    }
    Ok(RecipeNews::Inserted(entry))
}

/// Uses up the top one of a carried stack of scrolls.
fn take_carried(client: &mut Client, item: Id) -> Result<(), RecipeRefused> {
    let found = client.inventory.find(item).ok_or(RecipeRefused::Scroll)?;
    if found.holds_quest_item() || client.inventory.is_worn(item) {
        return Err(RecipeRefused::Scroll);
    }
    let taken = client.inventory.take_one(item, &mut new_id);
    taken.map(|_| ()).ok_or(RecipeRefused::Scroll)
}

/// Writes `formula` into the book under `name`, if the rules accept it and
/// the name fits.
fn written(
    client: &mut Client,
    world: &ServerWorld,
    formula: &Formula,
    name: &str,
) -> Result<RecipeNews, RecipeRefused> {
    let name = fitting_name(name).ok_or(RecipeRefused::Name)?;
    let skills = AlchemySkills::of(&client.sheet.skills);
    (formula.check(&world.herbs, skills)).map_err(|_| RecipeRefused::Formula)?;
    client.sheet.book.write(formula.clone(), name);
    just_written(client)
}

/// What was just written, at the book's front, to tell the client.
fn just_written(client: &Client) -> Result<RecipeNews, RecipeRefused> {
    match client.sheet.book.iter().next() {
        Some(Entry::Own(own)) => Ok(RecipeNews::Written(own.clone())),
        _ => Err(RecipeRefused::NotInBook),
    }
}

/// Marks `entry` a favourite or not: the recipe as the book now has it.
fn marked(client: &mut Client, entry: &Entry, favourite: bool) -> Result<Entry, RecipeRefused> {
    let marked = client.sheet.book.set_favourite(entry, favourite);
    marked.cloned().map_err(|why| match why {
        FavouriteRefused::NotThere => RecipeRefused::NotInBook,
        FavouriteRefused::Full => RecipeRefused::FavouritesFull,
    })
}

/// Writes `draft` into the book for `craft` under `name`, if the craft
/// takes drafts, the draft fits its kind and the name fits (crafting
/// foundations PR 3). Anyone may draft anything: skill counts on use.
fn drafted(
    client: &mut Client,
    craft: Craft,
    draft: &Draft,
    name: &str,
) -> Result<RecipeNews, RecipeRefused> {
    if !craft.takes_drafts() {
        return Err(RecipeRefused::Draft);
    }
    if !draft.fits() {
        return Err(RecipeRefused::Draft);
    }
    let name = fitting_name(name).ok_or(RecipeRefused::Name)?;
    client.sheet.book.write_draft(craft, *draft, name);
    just_written(client)
}

/// Takes `entry` out of the book, giving back the scroll it was read from.
fn removed(
    client: &mut Client,
    world: &mut ServerWorld,
    entry: &Entry,
) -> Result<(), RecipeRefused> {
    let removed = client
        .sheet
        .book
        .remove(entry)
        .ok_or(RecipeRefused::NotInBook)?;
    if let Some(form) = removed.scroll {
        give(
            client,
            world,
            new_item(form, 1, new_id(), Some(world.made_now())),
        );
    }
    Ok(())
}
