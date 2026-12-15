//! Floating eyes (Bestiary plan PR 16): a gaze holds a player or a mob it
//! looks at, never one behind it.

use shared::bonus::Source;
use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::id::Id;
use shared::spell::GAZE_EVERY_SECONDS;

use super::gaze_all;
use crate::connections::tests::TestClient;
use crate::entities::tests::{beside_a_mob, player};

/// Ticks enough for this many of an eye's gazes.
fn gazes(count: u64) -> u64 {
    count * GAZE_EVERY_SECONDS * shared::energy::ACTION_TICKS_PER_SECOND as u64
}

/// A floating eye (mob 0) three cells east of the player, after `target`
/// (the player when `None`) and facing `heading`.
fn eye(heading: Heading, target: Option<Id>) -> TestClient {
    let mut test = beside_a_mob(CreatureKind::FloatingEye, 3);
    let me = test.client.entity_id();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let eye = &mut population.mobs[0];
    eye.heading = heading;
    eye.target = Some(target.unwrap_or(me));
    test
}

/// Lets `ticks` go by with only the gaze running: who it held.
fn gaze_for(test: &mut TestClient, ticks: u64) -> Vec<(Id, Id)> {
    let mut held = Vec::new();
    for _ in 0..ticks {
        test.world.action_clock.advance(1);
        let tick = test.world.action_clock.ticks();
        let clients = std::slice::from_mut(&mut test.client);
        held.extend(gaze_all(clients, &mut test.world, tick));
    }
    held
}

fn gazed(test: &TestClient) -> bool {
    let effects = &test.client.sheet.effects.0;
    effects.iter().any(|it| it.source == Source::Gazed)
}

#[test]
fn an_eye_looking_at_a_player_holds_them_still() {
    let mut test = eye(Heading::WEST, None);
    let held = gaze_for(&mut test, gazes(12));
    assert!(!held.is_empty(), "never held in a dozen gazes");
    assert!(gazed(&test));
    // Its gaze holds them a few seconds, never longer than until the next.
    let me = test.client.entity_id();
    assert!(held.iter().all(|&(_, them)| them == me));
}

#[test]
fn an_eye_looking_away_never_holds_anyone() {
    let mut test = eye(Heading::EAST, None);
    assert!(gaze_for(&mut test, gazes(12)).is_empty());
    assert!(!gazed(&test));
}

#[test]
fn an_eye_never_gazes_with_no_one_in_its_sights() {
    let mut test = eye(Heading::WEST, None);
    let population = test.world.populations.0.values_mut().next().unwrap();
    population.mobs[0].target = None;
    assert!(gaze_for(&mut test, gazes(12)).is_empty());
}

#[test]
fn an_eye_holds_a_mob_it_looks_at() {
    let mut test = eye(Heading::WEST, None);
    let (x, y) = player(&test);
    let population = test.world.populations.0.values_mut().next().unwrap();
    assert!(population.mobs.len() >= 2, "a second mob to remake");
    let hare = population
        .remake_for_test(1, CreatureKind::Hare, (x + 1, y))
        .id;
    population.mobs[0].target = Some(hare);
    let held = gaze_for(&mut test, gazes(12));
    assert!(held.iter().any(|&(_, them)| them == hare));
}

#[test]
fn a_player_held_cannot_act_until_it_is_over() {
    let mut test = eye(Heading::WEST, None);
    // Gaze until it holds them, then look at once.
    for _ in 0..gazes(12) {
        test.world.action_clock.advance(1);
        let tick = test.world.action_clock.ticks();
        let clients = std::slice::from_mut(&mut test.client);
        if !gaze_all(clients, &mut test.world, tick).is_empty() {
            assert!(!test.client.ready_for_test(tick));
            let ticks =
                shared::spell::GAZE_SECONDS * shared::energy::ACTION_TICKS_PER_SECOND as u64;
            assert!(test.client.ready_for_test(tick + ticks + 1));
            return;
        }
    }
    panic!("never held in a dozen gazes");
}
