//! Natural venom (Bestiary plan PR 10): a red giant ant's sting poisons a
//! player or a mob it harms, as a coating's wound would; its bite never does.
//! A giant spider's bite and a giant scorpion's sting do too, the scorpion's
//! pincers never (PR 11); a giant centipede's bite too, a beetle's never
//! (PR 12).

use shared::bonus::Source;
use shared::coating::Wound;
use shared::combat::{Body, Natural, Swing};
use shared::creature::CreatureKind;

use super::fight::MobBlow;
use super::is_wounded;
use super::mob_blows::strike_mob;
use super::tests::{beside_a_mob, player};
use crate::connections::take_mob_blows;
use crate::connections::tests::TestClient;

/// A giant ant beside the player (mob 0), and a wolf (mob 1) beside it.
fn an_ant() -> TestClient {
    beside(CreatureKind::GiantAnt)
}

/// A `kind` beside the player (mob 0), and a wolf (mob 1) beside it.
fn beside(kind: CreatureKind) -> TestClient {
    let mut test = beside_a_mob(kind, 1);
    let (x, y) = player(&test);
    let population = test.world.populations.0.values_mut().next().unwrap();
    assert!(population.mobs.len() >= 2, "a second mob to remake");
    population.remake_for_test(1, CreatureKind::Wolf, (x + 2, y));
    test
}

/// The first mob's blow with `natural` at `target`, as landed (a giant ant
/// as of a stinging breed).
fn ant_blow(test: &TestClient, target: shared::id::Id, natural: Natural) -> MobBlow {
    let ant = test.world.populations.0.values().next().unwrap().mobs[0].clone();
    let fighter = ant.fighter();
    let extra = (ant.kind == CreatureKind::GiantAnt).then_some(Natural::Sting);
    let swing: Swing = (0..4)
        .map(|n| fighter.swing_with(n, extra))
        .find(|swing| swing.weapon.natural == Some(natural))
        .expect("it strikes with it");
    MobBlow::Landed {
        mob: ant.id,
        target,
        kind: ant.kind,
        attributes: ant.attributes,
        wielded: Box::new(ant.wielded),
        guard: Default::default(),
        skills: None,
        swing,
        body: Body::on(None, ant.spot, ant.size()),
    }
}

fn player_poisoned(test: &TestClient) -> bool {
    let effects = &test.client.sheet.effects.0;
    [Wound::Draining, Wound::Weakening]
        .into_iter()
        .all(|wound| effects.iter().any(|it| it.source == Source::Coated(wound)))
}

/// Lands the ant's `natural` blows on the player, tick after tick, until it
/// harms them (any blow may miss or be stopped): whether they were poisoned.
fn struck_player(natural: Natural) -> bool {
    struck_by(CreatureKind::GiantAnt, natural)
}

/// As `struck_player`, by a `kind`.
fn struck_by(kind: CreatureKind, natural: Natural) -> bool {
    let mut test = beside(kind);
    let me = test.client.entity_id();
    for _ in 0..60 {
        test.world.action_clock.advance(1);
        let tick = test.world.action_clock.ticks();
        let blow = ant_blow(&test, me, natural);
        let clients = std::slice::from_mut(&mut test.client);
        take_mob_blows(clients, &mut test.world, vec![blow], tick);
        if player_poisoned(&test) {
            return true;
        }
    }
    false
}

#[test]
fn a_red_ants_sting_poisons_a_player() {
    assert!(struck_player(Natural::Sting));
}

#[test]
fn an_ants_bite_never_poisons() {
    assert!(!struck_player(Natural::Bite));
}

#[test]
fn a_red_ants_sting_poisons_another_mob() {
    let mut test = an_ant();
    let place = *test.world.populations.0.keys().next().unwrap();
    let wolf = test.world.populations.0[&place].mobs[1].id;
    let mut poisoned = false;
    for _ in 0..60 {
        test.world.action_clock.advance(1);
        let tick = test.world.action_clock.ticks();
        let blow = ant_blow(&test, wolf, Natural::Sting);
        strike_mob(&mut test.world, place, blow, tick);
        let alive = test.world.populations.0[&place]
            .mobs
            .iter()
            .any(|it| it.id == wolf);
        poisoned = alive && is_wounded(&test.world, wolf);
        if poisoned || !alive {
            break;
        }
    }
    assert!(poisoned, "the wolf was never poisoned");
}

#[test]
fn a_giant_spiders_bite_poisons_a_player() {
    assert!(struck_by(CreatureKind::GiantSpider, Natural::Bite));
}

#[test]
fn a_giant_scorpions_sting_poisons_but_its_pincers_never_do() {
    assert!(struck_by(CreatureKind::GiantScorpion, Natural::Sting));
    assert!(!struck_by(CreatureKind::GiantScorpion, Natural::Claws));
}

#[test]
fn a_giant_centipedes_bite_poisons_but_a_beetles_jaws_never_do() {
    assert!(struck_by(CreatureKind::GiantCentipede, Natural::Bite));
    assert!(!struck_by(CreatureKind::GiantBeetle, Natural::Bite));
}
