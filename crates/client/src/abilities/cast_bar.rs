//! The bar while the player casts a spell (action feedback plan PR 3):
//! "Casting Ball of Fire" from the wind-up the server started
//! (`AbilityStarted` for Magic) through every step, finishing when the server
//! says the spell is over (`CastEnded`), called off when it fizzles or is
//! cancelled (Esc, moving), and with the connection or the player's life. How
//! full it is goes by the wind-up and the steps' waits
//! (`spell::steps_millis`), held short of full until it ends, as a missile's
//! flight can't be known ahead.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::{ClientMessage, Landed, ServerMessage, SpellbookAsk};
use shared::spell::{Spell, SpellKey, auto_name, steps_millis};

use crate::character::CharacterSheet;
use crate::common::{ProgressAsk, ProgressFill, Wording};
use crate::connection::{ConnectionGone, FromServer, ToServer};

/// The bar's key.
const KEY: &str = "cast";

/// How full the bar gets before the server says the spell is over.
const MOST_BEFORE_END: f32 = 0.97;

/// A spell asked for: from the book by its key (looked up as it begins, as
/// one may be stored and cast at once), or a design sent whole.
#[derive(Clone)]
enum Asked {
    Book(SpellKey),
    Design(Spell),
}

/// The spell last asked for, and the bar while one is cast.
#[derive(Resource, Default)]
pub(super) struct CastBar {
    asked: Option<Asked>,
    /// The ability begun last was the cast, so one called off or come to
    /// nothing is it; else the spell's later steps go on.
    begun_last: bool,
    /// When the cast began, and how long it should take, in seconds.
    open: Option<(f64, f64)>,
}

/// The spell asked for, and its words: "Casting" and its own name in the
/// book, or the automatic one.
fn casting(asked: &Asked, sheet: &CharacterSheet, wording: &Wording) -> Option<(String, Spell)> {
    let book = &sheet.0.spellbook;
    let (spell, name) = match asked {
        Asked::Book(key) => {
            let kept = book.by_key(*key)?;
            (kept.spell.clone(), kept.name.clone())
        }
        Asked::Design(spell) => {
            let kept = book.iter().find(|kept| kept.spell == *spell);
            (spell.clone(), kept.and_then(|kept| kept.name.clone()))
        }
    };
    let name = name.unwrap_or_else(|| auto_name(&spell, &wording.0));
    Some((format!("Casting {name}"), spell))
}

/// Keeps the spell asked for (from the book, or the design panel's Cast).
pub(super) fn note_cast_asked(mut to_server: MessageReader<ToServer>, mut bar: ResMut<CastBar>) {
    for ToServer(message) in to_server.read() {
        bar.asked = match message {
            ClientMessage::Spellbook(
                SpellbookAsk::Cast { spell, .. } | SpellbookAsk::CastAtItem { spell, .. },
            ) => Some(Asked::Book(*spell)),
            ClientMessage::Spellbook(SpellbookAsk::CastDesign { spell, .. }) => {
                Some(Asked::Design(spell.clone()))
            }
            _ => continue,
        };
    }
}

/// Calls the bar off, if it is open.
fn call_off(bar: &mut CastBar, asks: &mut MessageWriter<ProgressAsk>) {
    if bar.open.take().is_some() {
        asks.write(ProgressAsk::Cancel(KEY.to_owned()));
    }
}

/// The connection has gone, and any spell with it.
pub(super) fn stop_with_connection(
    _: On<ConnectionGone>,
    mut bar: ResMut<CastBar>,
    mut asks: MessageWriter<ProgressAsk>,
) {
    call_off(&mut bar, &mut asks);
}

/// Opens, fills, finishes and calls off the bar by what the server says.
pub(super) fn show_cast_bar(
    mut from_server: MessageReader<FromServer>,
    (time, sheet, wording): (Res<Time>, Res<CharacterSheet>, Res<Wording>),
    mut bar: ResMut<CastBar>,
    mut asks: MessageWriter<ProgressAsk>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        if let ServerMessage::AbilityStarted {
            who: None, ability, ..
        } = message
        {
            bar.begun_last = *ability == Ability::Magic;
        }
        match message {
            ServerMessage::AbilityStarted {
                who: None,
                ability: Ability::Magic,
                lands_in,
                ..
            } => {
                let asked = bar.asked.as_ref();
                let Some((text, spell)) = asked.and_then(|a| casting(a, &sheet, &wording)) else {
                    continue;
                };
                let wind_up = f64::from(*lands_in) / ACTION_TICKS_PER_SECOND;
                let steps = steps_millis(&spell, Some(&sheet.0.skills)) as f64 / 1000.0;
                bar.open = Some((now, (wind_up + steps).max(0.1)));
                asks.write(ProgressAsk::open(KEY, text, ProgressFill::Share(0.0)));
            }
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Fizzled | Landed::Cancelled,
                ..
            } if bar.begun_last => call_off(&mut bar, &mut asks),
            ServerMessage::Welcome { .. } | ServerMessage::Killed { .. } => {
                call_off(&mut bar, &mut asks);
            }
            ServerMessage::CastEnded if bar.open.is_some() => {
                bar.open = None;
                asks.write(ProgressAsk::Finish(KEY.to_owned()));
            }
            _ => {}
        }
    }
    if let Some((started, takes)) = bar.open {
        let share = ((now - started) / takes) as f32;
        let share = share.clamp(0.0, MOST_BEFORE_END);
        asks.write(ProgressAsk::Fill {
            key: KEY.to_owned(),
            share,
        });
    }
}

#[cfg(test)]
mod tests;
