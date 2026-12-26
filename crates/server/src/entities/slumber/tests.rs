use shared::flight::Flight;
use shared::noise::{Noise, Source};
use shared::protocol::{ClientMessage, ServerMessage};
use shared::spot::Spot;

use super::super::hoards::tests::{dragon, in_a_lair};
use super::super::make_noise;
use super::super::tests::run;
use super::*;
use crate::connections::tests::TestClient;

/// Puts the player this many cells west of the sleeping dragon.
fn go_beside(test: &mut TestClient, apart: i64) {
    let (x, y) = dragon(test).position;
    test.send(&[ClientMessage::DevTeleport { x: x - apart, y }]);
}

#[test]
fn it_sleeps_on_with_someone_quiet_beside_it() {
    let mut test = in_a_lair();
    go_beside(&mut test, 2);
    // Right in front of its eyes.
    dragon(&mut test).heading = shared::facing::Heading::WEST;
    run(&mut test, 200);
    let one = dragon(&mut test);
    assert!(one.asleep());
    assert_eq!((one.target, one.doing), (None, Doing::Idle));
    assert_eq!(one.flight(), Some(Flight::Landed));
}

#[test]
fn a_noise_wakes_it_and_it_comes_for_whoever_it_sees() {
    let mut test = in_a_lair();
    go_beside(&mut test, 2);
    dragon(&mut test).heading = shared::facing::Heading::WEST;
    let at = test.client.visit.as_ref().unwrap().spot();
    let place = test.client.visit.as_ref().unwrap().population();
    make_noise(&mut test.world, place, Source::Blow, at);
    run(&mut test, 1);
    assert!(!dragon(&mut test).asleep());
    // Before long, and maybe not for long: they don't last against it.
    let player = test.client.entity_id();
    let after_them = (0..100).any(|_| {
        run(&mut test, 1);
        dragon(&mut test).target == Some(player)
    });
    assert!(after_them);
}

#[test]
fn left_alone_it_goes_back_to_sleep() {
    let mut test = in_a_lair();
    let now = test.world.action_clock.ticks();
    let slumber = dragon(&mut test).slumber.as_mut().unwrap();
    (slumber.asleep, slumber.stirred) = (false, now);
    run(&mut test, SLEEPS_AFTER - 5);
    assert!(!dragon(&mut test).asleep());
    run(&mut test, 10);
    assert!(dragon(&mut test).asleep());
}

#[test]
fn asleep_it_hears_less() {
    let mut test = in_a_lair();
    let noise = Noise::new(Source::Blow, Spot::middle_of((0, 0)));
    let one = dragon(&mut test);
    assert!(one.dulled(noise).loudness < noise.loudness);
    one.slumber.as_mut().unwrap().asleep = false;
    assert_eq!(one.dulled(noise), noise);
}

#[test]
fn players_are_told_when_it_wakes() {
    let mut test = in_a_lair();
    go_beside(&mut test, 3);
    test.client.heading = shared::facing::Heading::EAST;
    let id = dragon(&mut test).id;
    test.send(&[]);
    dragon(&mut test).slumber.as_mut().unwrap().asleep = false;
    let told = test.send(&[]);
    assert!(told.contains(&ServerMessage::Asleep(id, false)), "{told:?}");
}

/// How often in 100 it wakes at one step or one handful of coins of someone
/// sneaking with `percent` skill, on the next cell but one corner of it.
fn wakes(percent: u32, coins: bool) -> usize {
    let mut test = in_a_lair();
    let place = test.client.visit.as_ref().unwrap().population();
    let (x, y) = dragon(&mut test).position;
    let at = Spot::middle_of((x - 1, y + 1));
    let hands = shared::noise::Footsteps {
        sneaking: true,
        searching: false,
        skill: shared::movement::FULL * percent / 100,
        armour_grams: 0,
        on_snow: false,
    };
    let noise = if coins {
        Noise::coins(at, hands)
    } else {
        Noise::footsteps(at, hands)
    };
    let mut woken = 0;
    for _ in 0..100 {
        let who = test.client.entity_id();
        super::super::make_noise_by(&mut test.world, place, noise, (who, Some(who)));
        run(&mut test, 1);
        woken += usize::from(!dragon(&mut test).asleep());
        // To sleep again, as if nothing had been.
        let one = dragon(&mut test);
        one.wariness = Default::default();
        one.doing = Doing::Idle;
        one.target = None;
        one.put_to_sleep();
    }
    woken
}

#[test]
fn a_beginner_wakes_it_and_a_master_can_empty_its_hoard() {
    let (steps, handfuls) = (wakes(0, false), wakes(0, true));
    assert!(steps > 50, "{steps}");
    assert!((20..steps).contains(&handfuls), "{handfuls}, {steps} steps");
    assert_eq!((wakes(100, false), wakes(100, true)), (0, 0));
}
