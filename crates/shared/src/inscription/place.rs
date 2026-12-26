//! Which place in a sentence each of its words takes: the grammar.
//! **When → Do → With (one or two) → Ending**, only the Do needed (owner).

use super::Word;

/// The most words in a sentence: one in each place, and two Withs.
pub const MOST_WORDS: usize = 5;

/// A word's place in a sentence, which decides what it means there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// What sets it off.
    When,
    /// What it does. A doing word alone is a Do too, only weaker.
    Do,
    /// What it does it with, or to whom.
    With,
    /// How it ends, or whom it spares.
    Ending,
    /// A thing on its own.
    Alone,
}

/// Each word's place, or the first word (its index) that has none. Every
/// beginning of a sentence that can be read can be read too.
///
/// - A thing first is the When, or alone if there is nothing more.
/// - If the first two are doing words, the first is the When. If only the
///   first is, it is the Do.
/// - After the Do come up to two things, then perhaps a doing word as the
///   Ending. Only the Do is needed, so an Ending may follow it at once, if
///   there is a When: without one, the first doing word would be that.
pub fn places(words: &[Word]) -> Result<Vec<Place>, usize> {
    let is_doing = |at: usize| matches!(words.get(at), Some(Word::Doing(_)));
    let mut places = match words {
        [] => return Err(0),
        [Word::Thing(_)] => return Ok(vec![Place::Alone]),
        [Word::Thing(_), Word::Thing(_), ..] => return Err(1),
        _ if is_doing(1) => vec![Place::When, Place::Do],
        _ => vec![Place::Do],
    };
    let does = places.len();
    for (at, word) in words.iter().enumerate().skip(does) {
        let ended = places.last() == Some(&Place::Ending);
        places.push(match word {
            _ if ended => return Err(at),
            Word::Doing(_) => Place::Ending,
            Word::Thing(_) if at < does + 2 => Place::With,
            Word::Thing(_) => return Err(at),
        });
    }
    Ok(places)
}
