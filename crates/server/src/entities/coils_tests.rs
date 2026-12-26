//! Snakes (Bestiary plan PR 13): a viper's bite poisons; a python's coils
//! hold a player or a mob still (`Tangle::Constricted`), its bite never does.

use shared::bonus::Source;
use shared::coating::Wound;
use shared::combat::{Body, Natural, Swing};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::ranged::Tangle;

use super::fight::MobBlow;
use super::is_tangled;
use super::mob_blows::strike_mob;
use super::tests::{beside_a_mob, player};
use crate::connections::take_mob_blows;
use crate::connections::tests::TestClient;

/// A `kind` beside the player (mob 0), and a hare (mob 1) beside it.
fn beside(kind: CreatureKind) -> TestClient {
    let mut test = beside_a_mob(kind, 1);
    let (x, y) = player(&test);
    let population = test.world.populations.0.values_mut().next().unwrap();
    assert!(population.mobs.len() >= 2, "a second mob to remake");
    population.remake_for_test(1, CreatureKind::Hare, (x + 2, y));
    test
}

/// The first mob's blow with `natural` at `target`, as landed.
fn blow(test: &TestClient, target: Id, natural: Natural) -> MobBlow {
    let snake = test.world.populations.0.values().next().unwrap().mobs[0].clone();
    let fighter = snake.fighter();
    let swing: Swing = (0..4)
        .map(|n| fighter.swing_with(n, None))
        .find(|swing| swing.weapon.natural == Some(natural))
        .expect("it strikes with it");
    MobBlow::Landed {
        mob: snake.id,
        target,
        kind: snake.kind,
        attributes: snake.attributes,
        wielded: Box::new(snake.wielded),
        guard: Default::default(),
        skills: None,
        swing,
        body: Body::on(None, snake.spot, snake.size()),
    }
}

/// Lands `kind`'s `natural` blows on the player, tick after tick, until
/// `done` (any blow may miss or be stopped): whether it ever was.
fn struck_until(kind: CreatureKind, natural: Natural, done: fn(&TestClient) -> bool) -> bool {
    let mut test = beside(kind);
    let me = test.client.entity_id();
    for _ in 0..60 {
        test.world.action_clock.advance(1);
        let tick = test.world.action_clock.ticks();
        let blow = blow(&test, me, natural);
        let clients = std::slice::from_mut(&mut test.client);
        take_mob_blows(clients, &mut test.world, vec![blow], tick);
        if done(&test) {
            return true;
        }
    }
    false
}

fn poisoned(test: &TestClient) -> bool {
    let effects = &test.client.sheet.effects.0;
    let draining = Source::Coated(Wound::Draining);
    effects.iter().any(|it| it.source == draining)
}

fn constricted(test: &TestClient) -> bool {
    let held = Source::Entangled(Tangle::Constricted);
    test.client
        .sheet
        .effects
        .0
        .iter()
        .any(|it| it.source == held)
}

#[test]
fn a_vipers_bite_poisons_a_player() {
    assert!(struck_until(CreatureKind::Viper, Natural::Bite, poisoned));
}

#[test]
fn a_pythons_coils_hold_a_player_still_and_its_bite_never_does() {
    assert!(struck_until(
        CreatureKind::Python,
        Natural::Coils,
        constricted
    ));
    assert!(!struck_until(
        CreatureKind::Python,
        Natural::Bite,
        constricted
    ));
}

#[test]
fn a_pythons_coils_hold_another_mob() {
    let mut test = beside(CreatureKind::Python);
    let place = *test.world.populations.0.keys().next().unwrap();
    let hare = test.world.populations.0[&place].mobs[1].id;
    let mut held = false;
    for _ in 0..60 {
        test.world.action_clock.advance(1);
        let tick = test.world.action_clock.ticks();
        let blow = blow(&test, hare, Natural::Coils);
        strike_mob(&mut test.world, place, blow, tick);
        held = is_tangled(&mut test.world, place, hare, Tangle::Constricted);
        let alive = test.world.populations.0[&place]
            .mobs
            .iter()
            .any(|it| it.id == hare);
        if held || !alive {
            break;
        }
    }
    assert!(held, "the hare was never held");
}

#[test]
fn it_is_seen_wound_round_whom_it_holds_until_they_are_free_or_it_turns_away() {
    let mut test = beside(CreatureKind::Wyrm);
    let me = test.client.entity_id();
    let place = *test.world.populations.0.keys().next().unwrap();
    let mob = test.world.populations.0[&place].mobs[0].id;
    let tick = test.world.action_clock.ticks();
    super::mob_grips(&mut test.world, place, mob, (me, tick + 40));
    let wyrm = &mut test.world.populations.0.get_mut(&place).unwrap().mobs[0];
    wyrm.target = Some(me);
    assert!(wyrm.gripping(tick) && wyrm.gripping(tick + 39));
    assert!(!wyrm.gripping(tick + 40));
    wyrm.target = None;
    assert!(!wyrm.gripping(tick));
}

#[test]
fn coils_that_take_hold_are_kept_as_its_grip() {
    let mut test = beside(CreatureKind::Python);
    let me = test.client.entity_id();
    let mut gripped = None;
    for _ in 0..60 {
        test.world.action_clock.advance(1);
        let tick = test.world.action_clock.ticks();
        let blow = blow(&test, me, Natural::Coils);
        let clients = std::slice::from_mut(&mut test.client);
        take_mob_blows(clients, &mut test.world, vec![blow], tick);
        let snake = &test.world.populations.0.values().next().unwrap().mobs[0];
        gripped = snake.fight.gripping;
        assert_eq!(gripped.is_some(), constricted(&test));
        if gripped.is_some() {
            break;
        }
    }
    assert_eq!(gripped.map(|(who, _)| who), Some(me));
}

#[test]
fn a_blow_after_the_one_that_killed_a_player_does_nothing() {
    let mut test = beside(CreatureKind::Viper);
    let me = test.client.entity_id();
    let tick = test.world.action_clock.ticks();
    for _ in 0..20 {
        test.client.kill_for_test(&mut test.world, tick);
        let effects = test.client.sheet.effects.clone();
        let blow = blow(&test, me, Natural::Bite);
        let clients = std::slice::from_mut(&mut test.client);
        take_mob_blows(clients, &mut test.world, vec![blow], tick);
        let limits = test.client.limits(tick);
        let vitals = &test.client.sheet.vitals;
        let health = vitals.at(shared::vitals::Vital::Health, limits, tick);
        assert_eq!(
            health,
            shared::vitals::Points::whole(limits.health),
            "whole again"
        );
        assert_eq!(test.client.sheet.effects, effects, "nor poisoned");
    }
}
