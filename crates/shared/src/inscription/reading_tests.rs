//! Whole inscriptions: spaces, repeats, addresses, and where they break.

use super::*;
use crate::hall::{GateCode, GatePlace, RUNES};

/// Marks as written: runes, `.` a space and `:` a double space. `?` is no rune.
fn marks(text: &str) -> Vec<Mark> {
    let mark = |c| match c {
        '.' => Mark::Space,
        ':' => Mark::DoubleSpace,
        '?' => Mark::Rune(200),
        _ => Mark::Rune(RUNES.iter().position(|&rune| rune == c).unwrap() as u8),
    };
    text.chars().map(mark).collect()
}

fn broken(text: &str) -> (usize, Why) {
    let broken = read(&marks(text)).expect_err(text);
    (broken.at, broken.why)
}

fn sets(text: &str) -> u8 {
    read(&marks(text)).expect(text).sets
}

// ᚱ rad, ᚩ os and ᛢ cweorð do; ᚳ cen, ᛗ mann and ᚸ gar are things.

#[test]
fn a_sentence_breaks_at_the_first_mark_without_a_place() {
    assert_eq!(broken(""), (0, Why::Empty));
    assert_eq!(broken("ᛗᚳ"), (1, Why::OutOfPlace));
    assert_eq!(broken("ᛢᚳᚸᛗ"), (3, Why::OutOfPlace));
    assert_eq!(broken("ᛗᛢᚳᚸᚩᚱ"), (5, Why::OutOfPlace));
    assert_eq!(broken("?"), (0, Why::NotARune));
    assert_eq!(broken("ᛗᛢ?"), (2, Why::NotARune));
    assert_eq!(
        broken("ᛗᚳ?"),
        (1, Why::OutOfPlace),
        "the first break counts"
    );
}

#[test]
fn a_space_breaks_a_sentence_and_hints_in_the_fourth_place() {
    assert_eq!(broken("."), (0, Why::Space));
    assert_eq!(broken("ᛗ.ᛢ"), (1, Why::Space));
    assert_eq!(broken("ᛗᛢᚳᚸ."), (4, Why::Space));
    assert_eq!(broken("ᛗᛢᚳ.ᚩ"), (3, Why::FourthSpace));
    assert_eq!(broken("ᛗᛢᚳ."), (3, Why::FourthSpace));
    assert_eq!(broken("ᛗᛢᚳ.ᚩᚩᚩ.ᚩ"), (3, Why::FourthSpace), "two spaces");
    assert_eq!(broken("ᛗᚳᚳ.ᚩ"), (1, Why::OutOfPlace), "never reached");
}

#[test]
fn six_to_eight_runes_with_a_space_after_three_are_an_address() {
    for after in 0..=7 {
        let text = format!("ᛗᛗᛗ.{}", "ᚩ".repeat(after));
        let reading = read(&marks(&text));
        let is_address = matches!(&reading, Ok(Reading { says: Says::Address(address), .. })
            if address.runes().len() == 3 + after);
        assert_eq!(is_address, (3..=5).contains(&after), "{text}");
        if !is_address {
            assert!(reading.is_err(), "{text}");
        }
    }
    // Even where the first three would read as a sentence.
    let reading = read(&marks("ᛗᛢᚳ.ᚩᚩᚩ")).unwrap();
    assert!(matches!(reading.says, Says::Address(_)));
    assert_eq!(broken("ᛗᛢᚳ.ᚩᚩ?"), (3, Why::FourthSpace));
}

#[test]
fn a_world_gates_code_is_taken() {
    let address = |code: GateCode| {
        let text: String = code.to_string();
        let marks = marks(&text.replace(crate::hall::SEPARATOR, "."));
        match read(&marks).unwrap().says {
            Says::Address(address) => address,
            says => panic!("{says:?}"),
        }
    };
    let code = GateCode::of(GatePlace::from_number(12_345));
    assert!(address(code).is_world_gates());
    // The same with a design that doesn't match is free.
    let mut free = code;
    free.0[0] ^= 1;
    assert_eq!(address(free).is_world_gates(), free.place().is_some());
    let six = read(&marks("ᛗᛗᛗ.ᛗᛗᛗ")).unwrap().says;
    assert!(matches!(six, Says::Address(address) if !address.is_world_gates()));
}

#[test]
fn a_double_space_repeats_the_same_set_up_to_five() {
    assert_eq!(sets("ᛢᚳ"), 1);
    assert_eq!(sets("ᛢᚳ:ᛢᚳ"), 2);
    assert_eq!(sets("ᛢᚳ:ᛢᚳ:ᛢᚳ:ᛢᚳ:ᛢᚳ"), 5);
    assert_eq!(broken("ᛢᚳ:ᛢᚳ:ᛢᚳ:ᛢᚳ:ᛢᚳ:ᛢᚳ"), (14, Why::TooManySets));
    assert_eq!(sets("ᛗᛗᛗ.ᛗᛗᛗ:ᛗᛗᛗ.ᛗᛗᛗ"), 2, "an address too");
}

#[test]
fn a_repeat_breaks_where_it_differs() {
    assert_eq!(broken("ᛢᚳ:ᛢᚸ"), (4, Why::Differs));
    assert_eq!(broken("ᛢᚳ:ᛢ"), (4, Why::Differs), "past the end");
    assert_eq!(broken("ᛢᚳ:ᛢᚳᚸ"), (5, Why::Differs));
    assert_eq!(broken("ᛢᚳ:ᛢᚳ:ᚱᚳ"), (6, Why::Differs));
    assert_eq!(broken("ᛢᚳ:"), (2, Why::Empty));
    assert_eq!(broken("ᛢᚳ::ᛢᚳ"), (2, Why::Empty));
    assert_eq!(broken(":ᛢᚳ"), (0, Why::Empty));
    assert_eq!(broken("ᚳᚳ:ᚳᚳ"), (1, Why::OutOfPlace), "the first set's own");
}

#[test]
fn repeats_grow_by_the_square_root() {
    let grown = |text: &str| read(&marks(text)).unwrap().grown(AREA_CELLS);
    assert_eq!(grown("ᛢᚳ"), 10);
    assert_eq!(grown("ᛢᚳ:ᛢᚳ"), 14);
    assert_eq!(grown("ᛢᚳ:ᛢᚳ:ᛢᚳ"), 17);
    assert_eq!(grown("ᛢᚳ:ᛢᚳ:ᛢᚳ:ᛢᚳ"), 20);
    assert_eq!(grown("ᛢᚳ:ᛢᚳ:ᛢᚳ:ᛢᚳ:ᛢᚳ"), 22);
    assert_eq!(grown("ᛗᛗᛗ.ᛗᛗᛗ:ᛗᛗᛗ.ᛗᛗᛗ"), 10, "nothing more");
    let two = read(&marks("ᛢᚳ:ᛢᚳ")).unwrap();
    assert_eq!(two.grown(u32::MAX), u32::MAX, "never overflows");
}

#[test]
fn the_next_runes_place_goes_by_what_is_written() {
    let place = |text: &str, rune: &str| {
        let [Mark::Rune(rune)] = marks(rune)[..] else {
            panic!("one rune");
        };
        place_if_added(&marks(text), rune)
    };
    assert_eq!(place("", "ᚳ"), Some(Place::Alone));
    assert_eq!(place("", "ᚱ"), Some(Place::Do));
    assert_eq!(place("ᛗ", "ᚱ"), Some(Place::Do));
    assert_eq!(place("ᛗ", "ᚳ"), None);
    assert_eq!(place("ᛗᚱ", "ᚳ"), Some(Place::With));
    assert_eq!(place("ᛗᚱ", "ᚩ"), Some(Place::Ending));
    assert_eq!(place("ᛗᚱᚳᚳᚩ", "ᚩ"), None, "full");
    assert_eq!(place("ᛗᚱ:", "ᛗ"), Some(Place::Alone), "a set begins again");
    assert_eq!(place("ᛗᚱᚳ.", "ᚳ"), None, "nothing says yet");
    assert_eq!(place_if_added(&[], 32), None);
}
