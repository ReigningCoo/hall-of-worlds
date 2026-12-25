//! An address longer than any gate's (endgame decision 20): eight places for
//! runes the player knows, filled one at a time and then dialled. Offered to
//! anyone who knows enough runes to fill it, whichever they are; only the server
//! knows whether anything answers.

use shared::astrolabe::{AstrolabeAsk, can_go_longer};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::BeyondNews;
use shared::rune::{BEYOND_LENGTH, KnownRunes, TriedKey};

use super::show::Shown;
use super::state::{More, Open};
use crate::dom::Dom;

/// The eight places, filled so far or not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Longer(pub(super) [Option<u8>; BEYOND_LENGTH]);

impl Longer {
    /// A rune goes in the first empty place, if it isn't in one.
    pub(super) fn put(&mut self, rune: u8) {
        let empty = self.0.iter_mut().find(|place| place.is_none());
        if let Some(place) = empty {
            *place = Some(rune);
        }
    }

    /// Whether `rune` can go in it.
    pub(super) fn takes(&self, rune: u8, known: KnownRunes) -> bool {
        known.knows(rune) && !self.0.contains(&Some(rune)) && self.0.contains(&None)
    }

    /// What to ask, once every place is filled.
    pub(super) fn full(&self) -> Option<AstrolabeAsk> {
        let mut runes = [0; BEYOND_LENGTH];
        for (rune, place) in runes.iter_mut().zip(self.0) {
            *rune = place?;
        }
        Some(AstrolabeAsk::Beyond(TriedKey(runes)))
    }
}

/// A place pressed gives its rune back.
pub(super) fn press_place(open: &mut Open, at: usize) {
    if let More::Longer(longer) = &mut open.more
        && let Some(place) = longer.0.get_mut(at)
    {
        *place = None;
    }
}

/// What came of dialling it, in words.
pub(super) fn answer_words(news: BeyondNews) -> String {
    match news {
        BeyondNews::Answers => "Something answers, from somewhere beyond the Hall. \
            The way there isn't open yet, so you leave the inn as before."
            .to_owned(),
        BeyondNews::Silent => "Nothing answers.".to_owned(),
        BeyondNews::Resting { ticks } => {
            let minutes = ticks.div_ceil(60 * ACTION_TICKS_PER_SECOND as u32).max(1);
            let word = if minutes == 1 { "minute" } else { "minutes" };
            format!("The Astrolabe is still. Try again in {minutes} {word}.")
        }
    }
}

pub(super) fn show_longer(now: &Shown, dom: &mut Dom) {
    let longer = match now.more {
        More::Longer(longer) => Some(longer),
        _ => None,
    };
    dom.set_flag("astrolabe/places", "hidden", longer.is_none());
    dom.set_flag("astrolabe/dial", "hidden", longer.is_none());
    let offered = longer.is_none() && can_go_longer(now.known);
    dom.set_flag("astrolabe/longer", "hidden", !offered);
    let answer = now.answer.filter(|_| longer.is_some());
    dom.set_flag("astrolabe/answer", "hidden", answer.is_none());
    if let Some(answer) = answer {
        dom.set_text("astrolabe/answer", answer_words(answer));
    }
    let Some(longer) = longer else {
        return;
    };
    dom.set_flag("astrolabe/dial", "disabled", longer.full().is_none());
    for (at, place) in longer.0.iter().enumerate() {
        let id = format!("astrolabe/place{at}");
        dom.set_flag(&id, "disabled", place.is_none());
    }
}
