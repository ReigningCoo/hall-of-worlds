use std::collections::HashSet;

use super::*;
use crate::hall::{GateCode, GatePlace, RUNES};
use crate::rng::Seed;

#[test]
fn the_key_is_always_eight_different_runes_and_any_may_be_in_it() {
    let mut counts = [0u32; RUNES.len()];
    let mut keys = HashSet::new();
    for server in 0..20_000 {
        let key = BeyondKey::new(Seed::new(server));
        assert_eq!(key, BeyondKey::new(Seed::new(server)));
        let different: HashSet<u8> = key.0.into_iter().collect();
        assert_eq!(different.len(), BEYOND_LENGTH, "{key:?}");
        for rune in key.0 {
            counts[usize::from(rune)] += 1;
        }
        keys.insert(key.0);
    }
    // 160,000 runes over 32: 5,000 each, give or take.
    assert!(
        counts.iter().all(|n| (4600..5400).contains(n)),
        "{counts:?}"
    );
    assert!(keys.len() > 19_990, "servers' keys differ");
}

#[test]
fn a_servers_key_never_changes_between_versions() {
    assert_eq!(BeyondKey::new(Seed::new(12345)).0, GOLDEN_KEY);
}

const GOLDEN_KEY: [u8; BEYOND_LENGTH] = [29, 3, 26, 31, 5, 7, 6, 10];

#[test]
fn the_key_needs_every_one_of_its_runes() {
    let key = BeyondKey::new(Seed::new(7));
    let mut known = KnownRunes::default();
    for rune in key.0 {
        assert!(!key.can_be_dialled(known));
        known.learn(rune);
    }
    assert!(key.can_be_dialled(known));
}

#[test]
fn a_gate_teaches_its_runes_from_the_left_each_once() {
    for number in (0..1000).map(|n| n * 4_294_967) {
        let code = GateCode::of(GatePlace::from_number(number));
        let mut known = KnownRunes::default();
        let mut learnt = Vec::new();
        while let Some(rune) = known.first_unknown(code) {
            known.learn(rune);
            learnt.push(rune);
        }
        let mut seen = HashSet::new();
        let expected: Vec<u8> = (code.0.into_iter())
            .filter(|&rune| seen.insert(rune))
            .collect();
        assert_eq!(learnt, expected, "{code}");
    }
}

#[test]
fn all_32_runes_fit_and_nothing_else_does() {
    let mut known = KnownRunes::default();
    known.learn(32);
    known.learn(255);
    assert_eq!(known, KnownRunes::default());
    for rune in 0..32 {
        assert!(!known.knows(rune));
        known.learn(rune);
        assert_eq!(
            known.iter().collect::<Vec<_>>(),
            (0..=rune).collect::<Vec<_>>()
        );
    }
    assert!(!known.knows(32));
}

#[test]
fn changing_a_rune_needs_both_known() {
    let mut known = KnownRunes::default();
    known.learn(3);
    known.learn(9);
    assert!(known.can_change(3, 9) && known.can_change(9, 3));
    assert!(!known.can_change(3, 4) && !known.can_change(4, 3));
}

#[test]
fn a_key_is_tried_with_eight_different_runes_all_known() {
    let mut known = KnownRunes::default();
    (0..8).for_each(|rune| known.learn(rune));
    assert!(TriedKey([7, 6, 5, 4, 3, 2, 1, 0]).can_be_tried(known));
    assert!(
        !TriedKey([7, 6, 5, 4, 3, 2, 1, 1]).can_be_tried(known),
        "twice"
    );
    assert!(
        !TriedKey([7, 6, 5, 4, 3, 2, 1, 8]).can_be_tried(known),
        "unknown"
    );
    assert!(!TriedKey([7, 6, 5, 4, 3, 2, 1, 200]).can_be_tried(known));
}

#[test]
fn only_the_key_itself_is_it_and_what_is_tried_is_never_shown() {
    let key = BeyondKey::new(Seed::new(5));
    assert!(key.is(TriedKey(key.0)));
    let mut near = key.0;
    near.swap(0, 7);
    assert!(!key.is(TriedKey(near)));
    assert_eq!(format!("{:?}", TriedKey(near)), "TriedKey(secret)");
}

#[test]
fn a_few_tries_come_together_and_then_one_at_a_time() {
    let now = 1_000_000;
    let mut whole = 0;
    for _ in 0..TRIES {
        whole = try_key(whole, now).expect("has tries");
    }
    assert_eq!(try_key(whole, now), Err(TRY_EVERY));
    assert_eq!(try_key(whole, now + TRY_EVERY - 1), Err(1));
    let later = now + TRY_EVERY;
    whole = try_key(whole, later).expect("one is back");
    assert_eq!(try_key(whole, later), Err(TRY_EVERY));
    // Never more of them for having waited longer.
    let long_after = whole + 1_000 * TRY_EVERY;
    assert_eq!(try_key(whole, long_after), Ok(long_after + TRY_EVERY));
}
