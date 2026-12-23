//! The spellbook (`ClientMessage::Spellbook`, magic plan PR 4): storing a
//! design checked against the character's skills, replacing one with a
//! changed design (its action bar slots following it), renaming, favourites
//! and removing, by `shared::spell::Spellbook`'s rules. Done at once, as it takes
//! no time; answered with `Sheet` if it could be done, else with only
//! `SpellbookRefused` (the client checks the same rules first).

use bevy::log::warn;
use shared::protocol::{ServerMessage, SpellbookAsk};
use shared::spell::{BookRefusal, SpellKey};

use super::Client;
use super::cast::Asked;
use crate::ServerWorld;

/// Answers one ask about the spellbook: `false` if the client has gone.
pub(super) fn answer(client: &mut Client, world: &ServerWorld, ask: SpellbookAsk) -> bool {
    match ask {
        SpellbookAsk::Cast { spell, target } => {
            return super::cast::ask_cast(client, Asked::Book(spell), target);
        }
        SpellbookAsk::CastDesign { spell, target } => {
            return super::cast::ask_cast(client, Asked::Design(spell), target);
        }
        SpellbookAsk::CastAtItem { spell, item } => {
            return super::cast::ask_cast_at_item(client, spell, item);
        }
        _ => {}
    }
    let skills = client.sheet.skills.clone();
    let book = &mut client.sheet.spellbook;
    let done = match &ask {
        SpellbookAsk::Store { spell, name } => {
            book.store(spell.clone(), name.as_deref(), Some(&skills))
        }
        SpellbookAsk::Replace { old, spell, name } => {
            let done = book.replace(old, spell.clone(), name.as_deref(), Some(&skills));
            if done.is_ok() {
                let (old, new) = (SpellKey::of(old), SpellKey::of(spell));
                client.action_bar.replace_spell(old, new);
                if !client.send_action_bar() {
                    return false;
                }
            }
            done
        }
        SpellbookAsk::Rename { spell, name } => book.rename(spell, name.as_deref()),
        SpellbookAsk::Favourite { spell, favourite } => book.set_favourite(spell, *favourite),
        SpellbookAsk::Remove { spell } => book.remove(spell).map(|_| ()),
        SpellbookAsk::Cast { .. }
        | SpellbookAsk::CastDesign { .. }
        | SpellbookAsk::CastAtItem { .. }
        | SpellbookAsk::Scribe { .. }
        | SpellbookAsk::Learn { .. } => return true,
    };
    let stored = matches!(ask, SpellbookAsk::Store { .. }) && done.is_ok();
    if stored {
        crate::quests::tutorial::deed(client, shared::tutorial::Deed::Designed);
    }
    match done {
        Ok(()) => client.unsaved = true,
        Err(why) => {
            let words = refusal(why);
            warn!(
                "{} had a spellbook change refused: {words}",
                client.in_log()
            );
            return client.link.send(&ServerMessage::SpellbookRefused(why));
        }
    }
    client.send_sheet(world.action_clock.ticks())
}

/// A refusal in words for the log (no names: they are the player's own text).
fn refusal(why: BookRefusal) -> String {
    match why {
        BookRefusal::Design(error) => format!("the design breaks the rules ({error:?})"),
        BookRefusal::Known => "that design is in the book already".to_owned(),
        BookRefusal::Full => "the book is full".to_owned(),
        BookRefusal::NotInBook => "no such spell in the book".to_owned(),
        BookRefusal::BadName => "the name isn't allowed".to_owned(),
    }
}
