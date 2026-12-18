//! Learning a spell from a scroll: its design stored in a spellbook under
//! the automatic name, by the book's rules, except that a where the reader
//! hasn't unlocked yet doesn't stop it: the spell is kept until their Magic
//! lets them cast it. The same for a player and for a hireling (PR 7 calls
//! `Spellbook::learn` for one).

use serde::{Deserialize, Serialize};

use crate::item::Item;
use crate::spell::{BookRefusal, DesignError, Spell, Spellbook, check};

/// Why a scroll wasn't learnt (and so not used up).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScrollRefused {
    /// It isn't a spell scroll.
    NotAScroll,
    /// Its design breaks the rules (not only a locked where).
    Broken,
    /// The book has the spell already: the scroll is kept.
    Known,
    /// The book is full.
    Full,
}

impl ScrollRefused {
    /// Why, in a few words, for the red line under the clothes and logs.
    pub fn words(self) -> &'static str {
        match self {
            Self::NotAScroll => "That isn't a spell scroll.",
            Self::Broken => "The spell on it can't be cast by anyone.",
            Self::Known => "You know this spell already.",
            Self::Full => "Your spellbook is full.",
        }
    }
}

impl Spellbook {
    /// Learns a design (a scroll's), at the front under the automatic name:
    /// refused if it breaks the rules for any reason but a where not
    /// unlocked yet, if it is known, or if the book is full.
    pub fn learn(&mut self, spell: &Spell) -> Result<(), ScrollRefused> {
        match check(spell, None) {
            Ok(()) | Err(DesignError::Locked(_)) => {}
            Err(_) => return Err(ScrollRefused::Broken),
        }
        match self.put_first(spell.clone(), None) {
            Ok(()) => Ok(()),
            Err(BookRefusal::Known) => Err(ScrollRefused::Known),
            Err(BookRefusal::Full) => Err(ScrollRefused::Full),
            Err(_) => Err(ScrollRefused::Broken),
        }
    }

    /// Learns the spell on `scroll`; the caller uses the scroll up on `Ok`.
    pub fn learn_scroll(&mut self, scroll: &Item) -> Result<(), ScrollRefused> {
        let form = scroll.spell_scroll().ok_or(ScrollRefused::NotAScroll)?;
        self.learn(&form.spell)
    }
}
