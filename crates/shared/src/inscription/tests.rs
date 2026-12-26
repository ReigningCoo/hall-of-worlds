//! The words, and the grammar: which place each word takes.

use super::*;
use crate::hall::RUNES;

/// Every sentence shape that can be read, D a doing word and T a thing, with
/// each word's place: written out by hand from the owner's rules.
const SHAPES: [(&str, &[Place]); 18] = {
    use Place::{Alone, Do, Ending, When, With};
    [
        ("T", &[Alone]),
        ("D", &[Do]),
        ("TD", &[When, Do]),
        ("DD", &[When, Do]),
        ("DT", &[Do, With]),
        ("TDT", &[When, Do, With]),
        ("DDT", &[When, Do, With]),
        ("DTT", &[Do, With, With]),
        ("TDD", &[When, Do, Ending]),
        ("DDD", &[When, Do, Ending]),
        ("DTD", &[Do, With, Ending]),
        ("TDTT", &[When, Do, With, With]),
        ("DDTT", &[When, Do, With, With]),
        ("TDTD", &[When, Do, With, Ending]),
        ("DDTD", &[When, Do, With, Ending]),
        ("DTTD", &[Do, With, With, Ending]),
        ("TDTTD", &[When, Do, With, With, Ending]),
        ("DDTTD", &[When, Do, With, With, Ending]),
    ]
};

fn shape_of(words: &[Word]) -> String {
    let letter = |word: &Word| match word {
        Word::Doing(_) => 'D',
        Word::Thing(_) => 'T',
    };
    words.iter().map(letter).collect()
}

/// What a shape should give: its places, or the first word that has none.
fn wanted(shape: &str) -> Result<&'static [Place], usize> {
    let known = |shape: &str| SHAPES.iter().find(|(known, _)| *known == shape);
    match known(shape) {
        Some((_, places)) => Ok(places),
        None => Err((1..shape.len())
            .rev()
            .find(|&length| known(&shape[..length]).is_some())
            .unwrap_or(0)),
    }
}

#[test]
fn twelve_runes_do_and_twenty_are_things() {
    let words: Vec<Word> = (0..RUNES.len() as u8).filter_map(Word::of).collect();
    assert_eq!(words.len(), 32);
    let doing = words.iter().filter(|word| matches!(word, Word::Doing(_)));
    assert_eq!(doing.count(), 12);
    for (rune, word) in words.iter().enumerate() {
        assert_eq!(usize::from(word.rune()), rune, "{word:?} is there once");
        // Each is the rune it is named after.
        let skill = crate::rune::skill_of(rune as u8).unwrap();
        let name = match word {
            Word::Doing(doing) => format!("{doing:?}"),
            Word::Thing(thing) => format!("{thing:?}"),
        };
        assert_eq!(name.to_lowercase(), skill.key());
    }
    assert_eq!(Word::of(32), None);
}

/// Every order of doing words and things, up to two more than a sentence
/// can have, so every pair of places is met.
#[test]
fn every_shape_reads_as_written_by_hand() {
    let (doing, thing) = (Word::Doing(Doing::Rad), Word::Thing(Thing::Cen));
    for length in 1..=MOST_WORDS + 2 {
        for bits in 0..1u32 << length {
            let word = |at| if bits >> at & 1 == 1 { doing } else { thing };
            let words: Vec<Word> = (0..length).map(word).collect();
            let shape = shape_of(&words);
            assert_eq!(
                places(&words).as_deref(),
                wanted(&shape).as_ref().copied(),
                "{shape}"
            );
        }
    }
    assert_eq!(places(&[]), Err(0));
}

/// All 33 million sentences of 5 runes and every shorter one, against the
/// shapes above: whatever the runes, only their shape decides.
#[test]
fn every_sentence_of_up_to_five_runes_reads_by_its_shape() {
    let words: Vec<Word> = (0..32).filter_map(Word::of).collect();
    let readable = std::thread::scope(|scope| {
        let threads: Vec<_> = (words.iter())
            .map(|&first| {
                let words = &words;
                scope.spawn(move || check_all(&mut vec![first], words))
            })
            .collect();
        let counts = threads.into_iter().map(|thread| thread.join().unwrap());
        counts.sum::<u64>()
    });
    // By the shapes: 12 for each D and 20 for each T.
    let ways = |shape: &str| -> u64 {
        let each = shape.chars().map(|c| if c == 'D' { 12 } else { 20 });
        each.product()
    };
    let wanted: u64 = SHAPES.iter().map(|(shape, _)| ways(shape)).sum();
    assert_eq!(readable, wanted);
}

/// Checks `sentence` and everything longer that begins with it; how many of
/// them can be read.
fn check_all(sentence: &mut Vec<Word>, words: &[Word]) -> u64 {
    let read = Sentence::of(sentence);
    if sentence.len() == MOST_WORDS {
        // Nearly all are this long, so they are only counted, which is much
        // quicker: the count is checked against the shapes.
        return u64::from(read.is_ok_and(|read| read.runes() == MOST_WORDS as u32));
    }
    let wanted = wanted(&shape_of(sentence));
    match (&read, wanted) {
        (Ok(read), Ok(_)) => assert_eq!(read.runes() as usize, sentence.len()),
        (Err(at), Err(wanted)) => assert_eq!(*at, wanted, "{sentence:?}"),
        _ => panic!("{sentence:?}: {read:?}"),
    }
    let mut readable = u64::from(read.is_ok());
    for &word in words {
        sentence.push(word);
        readable += check_all(sentence, words);
        sentence.pop();
    }
    readable
}

#[test]
fn each_word_lands_where_its_place_is() {
    use Doing::{Cweorth, Eolh, Os};
    use Thing::{Cen, Gar, Mann};
    let words = [
        Word::Thing(Mann),
        Word::Doing(Cweorth),
        Word::Thing(Cen),
        Word::Thing(Gar),
        Word::Doing(Eolh),
    ];
    let whole = Sentence::Does {
        when: Some(Word::Thing(Mann)),
        does: Cweorth,
        with: [Some(Cen), Some(Gar)],
        ending: Some(Eolh),
    };
    assert_eq!(Sentence::of(&words), Ok(whole));
    assert!(!whole.is_alone());
    // Without its When, the first doing word is the Do.
    let without = Sentence::Does {
        when: None,
        does: Cweorth,
        with: [Some(Cen), Some(Gar)],
        ending: Some(Eolh),
    };
    assert_eq!(Sentence::of(&words[1..]), Ok(without));
    let alone = Sentence::of(&[Word::Doing(Os)]).unwrap();
    assert!(alone.is_alone());
    assert_eq!(
        Sentence::of(&[Word::Thing(Cen)]),
        Ok(Sentence::Alone(Cen)),
        "a thing alone"
    );
}
