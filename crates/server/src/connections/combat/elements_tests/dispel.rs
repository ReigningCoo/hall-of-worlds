//! Light lasting and stacking, and Void alone dispelling (owner,
//! 2026-12-09): a Light cast again adds its time, two Voids on three Lights
//! leave one Light's time, and a spell with no where is cast off levels too.

use shared::bonus::Source;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::spell::{Effect, LIGHT_SECONDS, LIT, WARDED};

use super::{cast, magician, on_self};
use crate::connections::tests::TestClient;

/// Seconds left of the spell's `part` on the player, if it lies on them.
fn left(test: &TestClient, part: shared::spell::Part) -> Option<u64> {
    let tick = test.world.action_clock.ticks();
    let effect = (test.client.sheet.effects.0.iter()).find(|e| e.source == Source::Spell(part))?;
    let ticks = effect.end?.saturating_sub(tick);
    Some(ticks / ACTION_TICKS_PER_SECOND as u64)
}

#[test]
fn lights_cast_again_add_their_time() {
    let mut test = magician();
    let _ = cast(&mut test, &on_self(&[(Effect::Light, 1)]), None);
    let one = left(&test, LIT).expect("lit");
    assert!(one > LIGHT_SECONDS - 10 && one <= LIGHT_SECONDS, "{one}");
    let _ = cast(&mut test, &on_self(&[(Effect::Light, 2)]), None);
    let three = left(&test, LIT).expect("still lit");
    assert!(three > LIGHT_SECONDS * 3 - 20, "{three}");
}

#[test]
fn two_voids_leave_one_light_of_three() {
    let mut test = magician();
    let _ = cast(&mut test, &on_self(&[(Effect::Light, 3)]), None);
    let _ = cast(&mut test, &on_self(&[(Effect::Void, 2)]), None);
    let one = left(&test, LIT).expect("one Light left");
    assert!(one > LIGHT_SECONDS - 20 && one <= LIGHT_SECONDS, "{one}");
}

#[test]
fn a_void_cuts_the_soonest_to_end_first_and_spares_poison() {
    let mut test = magician();
    let _ = cast(&mut test, &on_self(&[(Effect::Light, 1)]), None);
    let _ = cast(&mut test, &on_self(&[(Effect::Warding, 1)]), None);
    let tick = test.world.action_clock.ticks();
    test.client.sheet.effects.add(shared::bonus::poison(tick));
    let _ = cast(&mut test, &on_self(&[(Effect::Void, 1)]), None);
    assert_eq!(left(&test, WARDED), None, "Warding, the shorter, went");
    assert!(left(&test, LIT).is_some(), "the Light stays");
    let poisoned = (test.client.sheet.effects.0.iter()).any(|e| e.source == Source::Poison);
    assert!(poisoned, "not a spell's, so not dispelled");
}

#[test]
fn light_on_oneself_is_cast_off_levels() {
    let mut test = TestClient::new();
    assert!(test.client.visit.is_none(), "on the world map");
    let _ = cast(&mut test, &on_self(&[(Effect::Light, 1)]), None);
    assert!(left(&test, LIT).is_some());
}
