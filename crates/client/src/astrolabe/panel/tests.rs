use bevy::prelude::*;
use shared::astrolabe::AstrolabeAsk;
use shared::hall::{CODE_LENGTH, GatePlace, RUNES};
use shared::protocol::BeyondNews;
use shared::rune::{BEYOND_LENGTH, KnownRunes, TriedKey};

use super::longer::{Longer, answer_words};
use super::markup::ASTROLABE;
use super::press::press;
use super::state::{More, Open};
use super::words::{can_change, hint, leads};

fn knowing(runes: &[u8]) -> KnownRunes {
    let mut known = KnownRunes::default();
    runes.iter().for_each(|&rune| known.learn(rune));
    known
}

#[test]
fn its_markup_is_good() {
    ASTROLABE.assert_good();
    for (kind, count) in [
        ("rune", CODE_LENGTH),
        ("pick", RUNES.len()),
        ("place", BEYOND_LENGTH),
    ] {
        for at in 0..count {
            let id = format!("id=\"{kind}{at}\"");
            assert!(ASTROLABE.source.contains(&id), "{id}");
        }
    }
}

#[test]
fn the_hands_and_a_planet_are_asked_for() {
    let mut open = Open::new(Entity::PLACEHOLDER);
    let (code, known) = (GatePlace::from_number(5).code(), KnownRunes::default());
    let on = press(&mut open, ("on", None), code, known);
    assert_eq!(on, Some(AstrolabeAsk::Turn { forward: true }));
    let back = press(&mut open, ("back", None), code, known);
    assert_eq!(back, Some(AstrolabeAsk::Turn { forward: false }));
    assert_eq!(press(&mut open, ("window", None), code, known), None);
    assert_eq!(open.more, More::Planets);
    open.planets = vec![3, 9];
    let planet = press(&mut open, ("planet", Some(1)), code, known);
    assert_eq!(planet, Some(AstrolabeAsk::Planet { seed: 9 }));
    assert_eq!(open.more, More::Nothing);
    assert_eq!(press(&mut open, ("planet", Some(2)), code, known), None);
}

#[test]
fn a_rune_is_changed_in_two_presses() {
    let mut open = Open::new(Entity::PLACEHOLDER);
    let code = GatePlace::from_number(5).code();
    let from = code.0[3];
    let to = (from + 1) % 32;
    let one = knowing(&[from]);
    assert!(!can_change(one, from));
    press(&mut open, ("rune3", None), code, one);
    assert_eq!(open.more, More::Nothing);
    let known = knowing(&[from, to]);
    press(&mut open, ("rune3", None), code, known);
    assert_eq!(open.more, More::Runes { at: 3, code });
    let ask = press(&mut open, (&format!("pick{to}"), None), code, known);
    assert_eq!(ask, Some(AstrolabeAsk::Rune { at: 3, from, to }));
    // The same rune pressed again puts the others away.
    press(&mut open, ("rune3", None), code, known);
    press(&mut open, ("rune3", None), code, known);
    assert_eq!(open.more, More::Nothing);
}

#[test]
fn it_says_why_nothing_can_be_changed() {
    let code = GatePlace::from_number(5).code();
    let absent = (0..32).filter(|rune| !code.0.contains(rune));
    let absent: Vec<u8> = absent.collect();
    let says = |known: &[u8]| hint(More::Nothing, code, knowing(known), 1);
    assert!(says(&[]).contains("no runes"));
    assert!(says(&code.0[..1]).contains("takes two"));
    assert!(says(&absent[..2]).contains("none of these"));
    assert!(says(&[code.0[0], absent[0]]).contains("glowing"));
    assert!(leads(None).contains("No gate"));
}

#[test]
fn a_longer_address_is_dialled_once_its_places_are_full() {
    let mut open = Open::new(Entity::PLACEHOLDER);
    let code = GatePlace::from_number(5).code();
    let known = knowing(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);
    let mut press = |name: &str| press(&mut open, (name, None), code, known);
    assert_eq!(press("longer"), None);
    for rune in 1..=8 {
        assert_eq!(press("dial"), None, "not full");
        // Twice, and one never learnt: neither goes in.
        for pick in [rune, rune, 20] {
            assert_eq!(press(&format!("pick{pick}")), None);
        }
    }
    let ask = |runes| Some(AstrolabeAsk::Beyond(TriedKey(runes)));
    assert_eq!(press("dial"), ask([1, 2, 3, 4, 5, 6, 7, 8]));
    press("place2");
    assert_eq!(press("dial"), None);
    press("pick9");
    assert_eq!(press("dial"), ask([1, 2, 9, 4, 5, 6, 7, 8]));
    // Anything else on the panel puts it away.
    press("window");
    assert_eq!(press("dial"), None);
    assert_eq!(open.more, More::Planets);
    assert_ne!(open.more, More::Longer(Longer::default()));
}

#[test]
fn it_says_what_came_of_the_longer_address() {
    assert!(answer_words(BeyondNews::Answers).contains("Something answers"));
    let words = |ticks| answer_words(BeyondNews::Resting { ticks });
    assert!(words(1).ends_with("in 1 minute."));
    assert!(words(1_201).ends_with("in 2 minutes."));
}
