//! Mobs' breath (dragons plan PR 2): a drake drawing it at a player three
//! cells away, seen coming, stepped out of, and what each kind does.

use shared::creature::CreatureKind;
use shared::livestock::stage_of;
use shared::protocol::{BreathNews, ClientMessage, ServerMessage};
use shared::spell::{CHILLED, POISONED};
use shared::vitals::Vital;

use super::*;
use crate::connections::tests::TestClient;

/// A player with a grown drake that breathes `kind` (or nothing, `None`)
/// three cells east of them, and room beyond it.
fn before_a_drake(kind: Option<BreathKind>) -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevEnterSite {
        kind: shared::poi::PoiKind::Castle,
        seed: 7,
        level: 0,
        ruin: 0,
    }]);
    let (x, y) = test.client.visit.as_ref().unwrap().room_to_walk_east(5);
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    let minutes = test.world.minutes().max(0.0) as u64;
    let id = (0..10_000)
        .map(Id::for_test)
        .find(|&id| {
            breath_of(CreatureKind::Drake, id, 0) == kind
                && stage_of(CreatureKind::Drake, id, minutes) == Stage::Adult
        })
        .expect("one of so many breathes it");
    let population = test.world.populations.0.values_mut().next().unwrap();
    population.mobs.truncate(1);
    let mob = population.remake_for_test(0, CreatureKind::Drake, (x + 3, y));
    mob.id = id;
    // Looking at them, whatever way its id would have had it face.
    mob.heading = shared::facing::Heading::WEST;
    test.client.unsaved = false;
    (test, id)
}

fn drake(test: &mut TestClient) -> &mut Mob {
    let population = test.world.populations.0.values_mut().next().unwrap();
    &mut population.mobs[0]
}

fn drawing(test: &mut TestClient) -> bool {
    drake(test).breathing().is_some()
}

/// Lets ticks go by with mobs acting.
fn run(test: &mut TestClient, ticks: u64) {
    for _ in 0..ticks {
        test.world.action_clock.advance(1);
        crate::entities::run_mobs(std::slice::from_mut(&mut test.client), &mut test.world);
    }
}

fn received(test: &mut TestClient) -> Vec<ServerMessage> {
    std::iter::from_fn(|| test.end.receive().unwrap()).collect()
}

/// Lets time go by until it draws its breath, if it does within `ticks`.
fn until_drawn(test: &mut TestClient, ticks: u64) -> bool {
    (0..ticks).any(|_| {
        run(test, 1);
        drawing(test)
    })
}

fn health(test: &TestClient) -> u32 {
    let tick = test.world.action_clock.ticks();
    let limits = test.client.limits(tick);
    let health = test.client.sheet.vitals.at(Vital::Health, limits, tick);
    health.milli()
}

/// Moves the player to `x` cells east of where the drake stands.
fn go_to(test: &mut TestClient, x: i64) {
    let (at, y) = drake(test).position;
    test.send(&[ClientMessage::DevTeleport { x: at + x, y }]);
}

#[test]
fn a_drake_draws_its_breath_and_burns_who_stands_in_it() {
    let (mut test, _) = before_a_drake(Some(BreathKind::Fire));
    assert!(until_drawn(&mut test, 200), "it breathes at someone near");
    let (at, before) = (drake(&mut test).position, health(&test));
    let heading = drake(&mut test).heading;
    run(&mut test, WIND_UP_TICKS - 1);
    assert!(drawing(&mut test), "still drawn, time to step aside");
    assert_eq!(health(&test), before, "nothing until it is out");
    assert_eq!(drake(&mut test).position, at, "it stands still");
    run(&mut test, 1);
    assert!(!drawing(&mut test));
    assert!(health(&test) < before, "caught in it");
    assert_eq!(drake(&mut test).heading, heading);
}

#[test]
fn stepping_out_of_the_way_saves_them() {
    let (mut test, _) = before_a_drake(Some(BreathKind::Fire));
    assert!(until_drawn(&mut test, 200));
    let heading = drake(&mut test).heading;
    let before = health(&test);
    go_to(&mut test, 2);
    run(&mut test, WIND_UP_TICKS);
    assert!(!drawing(&mut test), "it breathed all the same");
    assert!(health(&test) >= before);
    // The way it was aimed, whoever moved.
    assert_eq!(drake(&mut test).heading, heading);
}

#[test]
fn it_waits_before_breathing_again() {
    let (mut test, _) = before_a_drake(Some(BreathKind::Cold));
    assert!(until_drawn(&mut test, 200));
    // Out of its way, so it goes on fighting someone.
    go_to(&mut test, 2);
    run(&mut test, WIND_UP_TICKS);
    let ready = drake(&mut test).fight.breath_ready;
    while test.world.action_clock.ticks() + 1 < ready {
        run(&mut test, 1);
        assert!(!drawing(&mut test), "too soon");
    }
    assert!(ready >= WAIT_TICKS);
}

#[test]
fn a_drake_without_breath_only_bites() {
    let (mut test, _) = before_a_drake(None);
    assert!(!until_drawn(&mut test, 200));
}

#[test]
fn cold_and_poison_leave_what_their_spells_do() {
    // Chill takes hold or not, so a few are tried.
    let mut chilled = false;
    for _ in 0..6 {
        let (mut test, _) = before_a_drake(Some(BreathKind::Cold));
        assert!(until_drawn(&mut test, 200));
        run(&mut test, WIND_UP_TICKS);
        chilled |= test.client.sheet.has_spell(CHILLED);
        if chilled {
            break;
        }
    }
    assert!(chilled);
    let (mut test, _) = before_a_drake(Some(BreathKind::Poison));
    assert!(until_drawn(&mut test, 200));
    let before = health(&test);
    run(&mut test, WIND_UP_TICKS);
    assert!(test.client.sheet.has_spell(POISONED));
    assert!(before - health(&test) < 1000, "all of it over time");
}

#[test]
fn steam_leaves_a_cloud() {
    let (mut test, _) = before_a_drake(Some(BreathKind::Steam));
    assert!(until_drawn(&mut test, 200));
    received(&mut test);
    run(&mut test, WIND_UP_TICKS);
    let cloud = received(&mut test).into_iter().any(|message| {
        matches!(
            message,
            ServerMessage::Spell(shared::protocol::SpellNews::Clouds { .. })
        )
    });
    assert!(cloud);
}

#[test]
fn who_sees_it_is_told_as_it_is_drawn_and_as_it_comes_out() {
    let (mut test, id) = before_a_drake(Some(BreathKind::Fire));
    assert!(until_drawn(&mut test, 200));
    let heard = |test: &mut TestClient| -> Vec<BreathNews> {
        crate::entities::sync(std::slice::from_mut(&mut test.client), &mut test.world, &[]);
        (received(test).into_iter())
            .filter_map(|message| match message {
                ServerMessage::Breath(news) => Some(news),
                _ => None,
            })
            .collect()
    };
    let news = heard(&mut test);
    let [
        BreathNews::Begun {
            who, kind, millis, ..
        },
    ] = news[..]
    else {
        panic!("{news:?}");
    };
    assert_eq!((who, kind), (id, BreathKind::Fire));
    assert!(millis > 1000);
    // Once only.
    run(&mut test, 1);
    assert_eq!(heard(&mut test), []);
    run(&mut test, WIND_UP_TICKS - 1);
    let news = heard(&mut test);
    assert!(
        matches!(&news[..], [BreathNews::Out { ends, .. }, BreathNews::Over(_)] if !ends.is_empty()),
        "{news:?}"
    );
}

#[test]
fn its_own_kind_is_spared() {
    let (mut test, _) = before_a_drake(Some(BreathKind::Fire));
    let place = test.client.visit.as_ref().unwrap().population();
    let (x, y) = drake(&mut test).position;
    let mut kin = drake(&mut test).clone();
    kin.id = Id::for_test(99_999);
    kin.put((x - 2, y));
    let population = test.world.populations.0.values_mut().next().unwrap();
    population.mobs.push(kin);
    let me = &population.mobs[0];
    let (body, them) = (me.body(None), population.mobs[1].body(None));
    let aim = Aim::at(&body, &them).unwrap();
    let breath = Breathing {
        mob: me.id,
        kind: BreathKind::Fire,
        mouth: 0,
        aim,
    };
    let kin_health = |test: &TestClient| {
        let population = test.world.populations.0.values().next().unwrap();
        population.mobs[1].health(test.world.action_clock.ticks())
    };
    let (mine, theirs) = (health(&test), kin_health(&test));
    let alone = std::slice::from_mut(&mut test.client);
    assert!(crate::connections::cast::breathe_out(
        alone,
        &mut test.world,
        place,
        breath
    ));
    assert!(health(&test) < mine);
    assert_eq!(kin_health(&test), theirs);
}

#[test]
fn more_enemies_and_ones_not_yet_beside_it_draw_a_breath_sooner() {
    let one = chance(1, true, false);
    assert!(one > 0 && one < 50, "blows still come first: {one}");
    assert!(chance(1, false, false) > one);
    assert!(chance(3, true, false) > chance(2, true, false));
    assert_eq!(chance(50, false, false), MOST);
    assert!(chance(1, true, true) > 50, "from the air it comes first");
}
