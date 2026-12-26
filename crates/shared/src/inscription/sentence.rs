//! A sentence that can be read, by what each word does in it.

use super::{Doing, Place, Thing, Word, places};

/// What an inscription says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sentence {
    /// A thing on its own: a weaker effect of its own.
    Alone(Thing),
    /// Something done.
    Does {
        /// What sets it off. `None`: it works all the time.
        when: Option<Word>,
        does: Doing,
        /// The second only ever with a first.
        with: [Option<Thing>; 2],
        ending: Option<Doing>,
    },
}

impl Sentence {
    /// The sentence these words make, or the first word without a place.
    pub fn of(words: &[Word]) -> Result<Self, usize> {
        let places = places(words)?;
        let (mut when, mut does, mut ending) = (None, None, None);
        let mut with = [None; 2];
        for (&word, place) in words.iter().zip(places) {
            match (place, word) {
                (Place::Alone, Word::Thing(thing)) => return Ok(Self::Alone(thing)),
                (Place::When, _) => when = Some(word),
                (Place::Do, Word::Doing(doing)) => does = Some(doing),
                (Place::With, Word::Thing(thing)) if with[0].is_none() => with[0] = Some(thing),
                (Place::With, Word::Thing(thing)) => with[1] = Some(thing),
                (Place::Ending, Word::Doing(doing)) => ending = Some(doing),
                _ => unreachable!("`places` gives doing words and things their own places"),
            }
        }
        Ok(Self::Does {
            when,
            does: does.expect("`places` always gives a Do"),
            with,
            ending,
        })
    }

    /// How many runes it has: 1 to `MOST_WORDS`.
    pub fn runes(&self) -> u32 {
        match self {
            Self::Alone(_) => 1,
            Self::Does {
                when, with, ending, ..
            } => {
                let with = with.iter().flatten().count() as u32;
                1 + u32::from(when.is_some()) + with + u32::from(ending.is_some())
            }
        }
    }

    /// Whether it is a single rune, which does something weaker (owner).
    pub fn is_alone(&self) -> bool {
        self.runes() == 1
    }
}
