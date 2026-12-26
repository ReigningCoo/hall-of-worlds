//! Reading a whole inscription: its sets, and what they say.

use super::{Address, Break, MOST_SETS, Mark, Place, SPACE_AT, Sentence, Why, Word, places};

/// How far round itself an inscription works, in cells, unless its rune says
/// otherwise (owner). Repeats stretch it (`Reading::grown`).
pub const AREA_CELLS: u32 = 10;

/// An inscription that can be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub says: Says,
    /// How many times it is written: 1 to `MOST_SETS`.
    pub sets: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    Sentence(Sentence),
    Address(Address),
}

/// Reads what is written, or says where it breaks.
pub fn read(marks: &[Mark]) -> Result<Reading, Break> {
    let mut sets = marks.split(|&mark| mark == Mark::DoubleSpace);
    // `split` always gives at least one set, if an empty one.
    let first = sets.next().unwrap_or_default();
    let says = read_set(first)?;
    let mut count = 1;
    // Where the double space before each further set is.
    let mut double_space = first.len();
    for set in sets {
        let broken = |at, why| Err(Break { at, why });
        if count == MOST_SETS {
            return broken(double_space, Why::TooManySets);
        }
        if set.is_empty() {
            return broken(double_space, Why::Empty);
        }
        if set != first {
            let same = set.iter().zip(first).take_while(|(a, b)| a == b).count();
            return broken(double_space + 1 + same, Why::Differs);
        }
        count += 1;
        double_space += 1 + set.len();
    }
    Ok(Reading {
        says,
        sets: count as u8,
    })
}

/// Reads one set: an address, or a sentence.
fn read_set(set: &[Mark]) -> Result<Says, Break> {
    if let Some(address) = Address::of(set) {
        return Ok(Says::Address(address));
    }
    let words = leading_words(set);
    // What stopped the words, if anything did.
    let stopped = set.get(words.len()).map(|mark| Break {
        at: words.len(),
        why: match mark {
            Mark::Rune(_) => Why::NotARune,
            _ if words.len() == SPACE_AT => Why::FourthSpace,
            _ => Why::Space,
        },
    });
    match (Sentence::of(&words), stopped) {
        (Ok(sentence), None) => Ok(Says::Sentence(sentence)),
        (Err(0), None) => Err(Break {
            at: 0,
            why: Why::Empty,
        }),
        (Err(at), _) if at < words.len() => Err(Break {
            at,
            why: Why::OutOfPlace,
        }),
        (_, Some(stopped)) => Err(stopped),
        (Err(_), None) => unreachable!("only no words at all have no word to break at"),
    }
}

/// The words before the first mark that isn't one.
fn leading_words(set: &[Mark]) -> Vec<Word> {
    let word = |&mark: &Mark| match mark {
        Mark::Rune(rune) => Word::of(rune),
        _ => None,
    };
    set.iter().map_while(word).collect()
}

/// The place `rune` would take if it were written next, after `marks`: which
/// line of its row the tooltip picks out. `None` if it would have none, or
/// nothing says yet (in an address). What is written later may still change
/// it: a first doing word is the Do until another follows it.
pub fn place_if_added(marks: &[Mark], rune: u8) -> Option<Place> {
    let set = marks.rsplit(|&mark| mark == Mark::DoubleSpace).next()?;
    let mut words = leading_words(set);
    if words.len() < set.len() {
        return None;
    }
    words.push(Word::of(rune)?);
    places(&words).ok()?.last().copied()
}

impl Reading {
    /// How many runes one set of it has.
    pub fn runes(&self) -> u32 {
        match &self.says {
            Says::Sentence(sentence) => sentence.runes(),
            Says::Address(address) => address.runes().len() as u32,
        }
    }

    /// A power, range or duration as its repeats make it: times the square
    /// root of its sets (Claude), rounded down. An address gains nothing from
    /// being repeated (owner).
    pub fn grown(&self, amount: u32) -> u32 {
        if matches!(self.says, Says::Address(_)) {
            return amount;
        }
        // The root in ten-thousandths, in whole numbers so both sides agree.
        let root = (u64::from(self.sets) * 100_000_000).isqrt();
        (u64::from(amount) * root / 10_000).min(u32::MAX.into()) as u32
    }
}
