//! The runes' rows, in every language.

use super::*;
use crate::lang::{Lang, Language};

#[test]
fn every_rune_has_its_whole_row_in_every_language() {
    for language in Language::ALL {
        let lang = Lang::new(language);
        for rune in 0..32 {
            let row = rune_row(rune, &lang).expect("a rune");
            let words = (row.lines.iter()).flat_map(|line| [&line.heading, &line.effect]);
            for text in words.chain([&row.name]) {
                assert!(!text.is_empty() && !text.contains("rune-"), "{text}");
            }
            let places: Vec<Place> = row.lines.iter().map(|line| line.place).collect();
            assert_eq!(places, Word::of(rune).unwrap().places());
        }
        assert_eq!(rune_row(32, &lang), None);
    }
}

#[test]
fn a_runes_name_is_its_skills() {
    let lang = Lang::new(Language::English);
    for rune in 0..32 {
        let skill = crate::rune::skill_of(rune).unwrap();
        assert_eq!(rune_row(rune, &lang).unwrap().name, skill.name());
    }
}

#[test]
fn a_row_reads_as_the_table() {
    let lang = Lang::new(Language::English);
    let row = rune_row(Word::Doing(Doing::Os).rune(), &lang).unwrap();
    let effects: Vec<&str> = row.lines.iter().map(|line| line.effect.as_str()).collect();
    assert_eq!(
        effects,
        [
            "A loud noise",
            "Says the words its writer gave it",
            "Also tells its writer"
        ]
    );
}

/// The place picked out is always one of the row's.
#[test]
fn the_place_a_rune_takes_is_in_its_row() {
    let start = [
        Word::Thing(Thing::Mann),
        Word::Doing(Doing::Rad),
        Word::Thing(Thing::Cen),
    ];
    let start: Vec<Mark> = (start.iter()).map(|word| Mark::Rune(word.rune())).collect();
    for length in 0..=start.len() {
        for rune in 0..32 {
            if let Some(place) = place_if_added(&start[..length], rune) {
                assert!(Word::of(rune).unwrap().places().contains(&place));
            }
        }
    }
}
