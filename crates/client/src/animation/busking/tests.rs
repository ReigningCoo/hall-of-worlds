use super::*;

#[test]
fn a_swan_raises_its_wings_at_anyone_close_and_sooner_for_its_cygnets() {
    let at = (10, 10);
    assert!(raises(at, true, &[(13, 10)], &[]));
    assert!(!raises(at, true, &[(14, 10)], &[]));
    assert!(!raises(at, false, &[(11, 10)], &[]));
    // With a cygnet by it: from further, and on land.
    assert!(raises(at, false, &[(16, 10)], &[(11, 12)]));
    assert!(!raises(at, false, &[(17, 10)], &[(11, 12)]));
    assert!(!raises(at, true, &[(16, 10)], &[(16, 16)]));
}

#[test]
fn now_and_then_it_does_so_for_no_reason() {
    let id = shared::id::Id::for_test(9);
    let spells = 2000;
    let raised = (0..spells)
        .filter(|&spell| at_random(id, spell as f32 * SPELL_SECONDS + 1.0))
        .count();
    assert!((100..300).contains(&raised), "{raised}");
}
