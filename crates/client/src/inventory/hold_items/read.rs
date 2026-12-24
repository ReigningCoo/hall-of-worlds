//! Reading a recipe scroll into the recipe book, or learning a spell scroll
//! into the spellbook (companions' home PR 6), by letting go of it on the
//! clothes panel (`Target::Body`), carried or from the ground, as eating is
//! (`eat`): `RecipeAsk::Insert` or `SpellbookAsk::Learn`, one scroll used up
//! at once as the server will, the rest of the stack staying where it was.
//! A scroll known already is kept, and the line under the clothes says so.
//! The server then tells `RecipeNews::Inserted`, which opens the reading panel
//! (`cooking`), or the sheet with the spell in the book.

use bevy::prelude::*;
use shared::energy::handling_cost;
use shared::id::Id;
use shared::item::{Inventory, Item};
use shared::protocol::{ClientMessage, RecipeAsk, SpellbookAsk};
use shared::recipe::RECIPE_GRAMS;
use shared::sheet::Sheet;
use shared::spell::MOST_SPELLS;

use super::super::hold::Target;
use super::super::{Carried, HeldBy, Holding};
use super::Outbox;
use crate::common::{GROUND, HeldStock, SpentEnergy, TookItem};
use crate::connection::ToServer;

/// What the line under the clothes says of a scroll the book has.
pub(in crate::inventory) const ALREADY_KNOWN: &str = "Already in your recipe book";
/// The same of a spell scroll whose spell is in the spellbook, or with no room.
const SPELL_KNOWN: &str = "Already in your spellbook";
const BOOK_FULL: &str = "Your spellbook is full";

/// Whether it is a scroll read on the clothes: a recipe or a spell scroll.
pub(super) fn is_scroll(item: &Item) -> bool {
    item.recipe().is_some() || item.spell_scroll().is_some()
}

/// The recipe scroll held, if it is one: its stack's id (carried, or lying
/// in reach) and the stack. Never someone's stock or a worn one.
pub(super) fn held_scroll(carried: &Inventory, holding: &Holding, held: Id) -> Option<(Id, Item)> {
    if let Some((with, item)) = &holding.stock {
        let scroll = *with == GROUND && is_scroll(item);
        return scroll.then(|| (held, item.clone()));
    }
    let group = holding.group.as_ref().map(|(stack, _)| *stack);
    let counted = holding.counted.map(|(stack, _)| stack);
    let stack = group.or(counted).unwrap_or(held);
    let item = carried.find(stack)?;
    (is_scroll(item) && !carried.is_worn(stack)).then(|| (stack, item.clone()))
}

/// Whether the sheet's books would take one of `scroll`: a real dish the
/// recipe book hasn't, a spell the spellbook hasn't with room for it.
pub(super) fn readable(sheet: &Sheet, scroll: &Item) -> bool {
    refused(sheet, scroll).is_none()
}

/// Why one of `scroll` wouldn't be read, in the words under the clothes.
fn refused(sheet: &Sheet, scroll: &Item) -> Option<&'static str> {
    if let Some(form) = scroll.spell_scroll() {
        if sheet.spellbook.knows(&form.spell) {
            return Some(SPELL_KNOWN);
        }
        let full = sheet.spellbook.len() >= MOST_SPELLS;
        return full.then_some(BOOK_FULL);
    }
    let fine = (scroll.recipe()).is_some_and(|form| form.is_known() && !sheet.book.knows(form));
    (!fine).then_some(ALREADY_KNOWN)
}

/// Reads the scroll held, if it is let go of on the clothes: whether it was
/// one (nothing else is then done with it).
pub(super) fn read_on(
    held: HeldBy,
    aim: Target,
    holding: &mut ResMut<Holding>,
    carried: &mut ResMut<Carried>,
    held_stock: &mut ResMut<HeldStock>,
    out: &mut Outbox,
) -> bool {
    if !matches!(aim, Target::Body { .. }) {
        return false;
    }
    let Some((stack, item)) = held_scroll(&carried.0, holding, held.item.id) else {
        return false;
    };
    let from = holding.stock.take().map(|(with, _)| with);
    held_stock.set_if_neq(HeldStock(None));
    holding.group.take();
    holding.counted.take();
    if let Some(why) = refused(&out.sheet.0, &item) {
        let (note, _, time, _) = &mut out.wear;
        note.say_words(why.to_owned(), time.elapsed_secs_f64());
        return true;
    }
    let ask = match item.spell_scroll() {
        Some(_) => ClientMessage::Spellbook(SpellbookAsk::Learn { item: stack }),
        None => ClientMessage::Recipe(RecipeAsk::Insert { item: stack }),
    };
    out.to_server.write(ToServer(ask));
    out.spent.write(SpentEnergy(handling_cost(RECIPE_GRAMS)));
    match from {
        // One off the ground; all of it if it was the last.
        Some(with) if item.count() <= 1 => {
            out.took.write(TookItem { with, item: stack });
        }
        Some(_) => {}
        None => {
            carried.0.take_one(stack, &mut || holding.stand_in());
        }
    }
    true
}
