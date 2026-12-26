//! A paralysis dispelled gives back the time still owed for it, and nothing
//! else held for.

use shared::bonus::{Effect, EndsOn, Source};
use shared::ranged::{Tangle, hold};
use shared::spell::PARALYSED;

use super::*;
use crate::connections::tests::TestClient;

/// How long the paralysis is laid for, in ticks.
const TICKS: u64 = 100;

fn paralysed() -> (TestClient, u64) {
    let mut test = TestClient::new();
    let now = test.world.action_clock.ticks();
    let effect = Effect {
        source: Source::Spell(PARALYSED),
        bonuses: Vec::new(),
        start: now,
        end: Some(now + TICKS),
        ends_on: EndsOn::NOTHING,
    };
    test.client.lay_effect(effect, now);
    assert!(!test.client.ready_for_test(now + TICKS - 2));
    (test, now)
}

#[test]
fn dispelled_they_can_act_at_once() {
    let (mut test, now) = paralysed();
    assert!(end_on_player(&mut test.client, Ends::Spells, now + 10));
    assert!(test.client.ready_for_test(now + 10));
}

#[test]
fn a_net_holds_on_when_a_paralysis_is_dispelled() {
    let (mut test, now) = paralysed();
    // For another 100 ticks, in milliseconds.
    let net = hold(Tangle::Netted, now, TICKS * 50);
    test.client.lay_effect(net, now);
    assert!(end_on_player(&mut test.client, Ends::Spells, now));
    assert!(!test.client.ready_for_test(now + TICKS - 2));
    assert!(test.client.ready_for_test(now + TICKS));
}

#[test]
fn what_ends_other_effects_leaves_a_paralysis() {
    let (mut test, now) = paralysed();
    end_on_player(&mut test.client, Ends::Illusion, now + 10);
    assert!(!test.client.ready_for_test(now + TICKS - 2));
}

#[test]
fn slowed_since_they_get_back_what_was_taken() {
    let (mut test, now) = paralysed();
    test.client.energy.settle(now + 10, test.client.speed);
    test.client.speed /= 2;
    assert!(end_on_player(&mut test.client, Ends::Spells, now + 10));
    assert!(test.client.ready_for_test(now + 10));
}
