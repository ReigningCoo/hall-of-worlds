//! A Calm on a mob: it stops fleeing and lets anyone come close (`timid.rs`,
//! `spells.rs`), until any harm takes it off (`harmed.rs`, owner, 2026-12-17).

use shared::bonus::{Effect, EndsOn, Source};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::spell::{CALMED, FRIGHTENED, Part};
use shared::vitals::Points;

use super::spells::lay_on_mob;
use super::tests::{beside_a_mob, player, the_mob};
use super::timid::{far_enough, too_near};
use super::{Doing, Harmer, Spot, harm_mob};
use crate::connections::tests::TestClient;

/// The tester as a harmer or caster.
fn tester(test: &TestClient) -> Harmer {
    Harmer {
        id: test.client.entity_id(),
        position: player(test),
        kind: CreatureKind::Human,
        member: None,
        struck: None,
        critical: false,
        how: shared::combat::HarmKind::Magic,
    }
}

/// Lays a Calm on the test's mob, lasting a long while: whether it took.
fn calm(test: &mut TestClient) -> bool {
    lay(test, CALMED)
}

/// Lays what `part` leaves on the test's mob, lasting a long while: whether
/// it took.
fn lay(test: &mut TestClient, part: Part) -> bool {
    let place = *test.world.populations.0.keys().next().unwrap();
    let mob = the_mob(test).id;
    let tick = test.world.action_clock.ticks();
    let effect = Effect {
        source: Source::Spell(part),
        bonuses: Vec::new(),
        start: tick,
        end: Some(tick + 100_000),
        ends_on: EndsOn::NOTHING,
    };
    let by = tester(test);
    lay_on_mob(&mut test.world, place, mob, effect, by, tick)
}

/// Harms the test's mob by `harm`.
fn harm(test: &mut TestClient, harm: Points) {
    let place = *test.world.populations.0.keys().next().unwrap();
    let mob = the_mob(test).id;
    let tick = test.world.action_clock.ticks();
    let by = tester(test);
    harm_mob(&mut test.world, (place, place.1), mob, harm, by, tick).expect("harmed");
}

#[test]
fn a_calmed_timid_mob_lets_someone_stand_next_to_it() {
    let mut test = beside_a_mob(CreatureKind::Chicken, 1);
    let mob = the_mob(&test);
    let beside = Spot {
        id: Id::for_test(9),
        character: None,
        kind: CreatureKind::Human,
        position: player(&test),
        at: shared::spot::Spot::middle_of(player(&test)),
        scent: 100,
        member: None,
        flight: None,
        sneaking: false,
    };
    assert!(too_near(&mob, &beside));
    assert!(calm(&mut test));
    let mob = the_mob(&test);
    assert!(!too_near(&mob, &beside));
    assert!(far_enough(&mob, &beside));
}

#[test]
fn a_fleeing_mob_calmed_stops_at_once() {
    let mut test = beside_a_mob(CreatureKind::Chicken, 1);
    let from = test.client.entity_id();
    for doing in [
        Doing::Fleeing {
            from,
            struck: false,
        },
        Doing::Breakout {
            from,
            blows: 2,
            past: None,
        },
    ] {
        let population = test.world.populations.0.values_mut().next().unwrap();
        population.mobs[0].doing = doing;
        assert!(calm(&mut test));
        assert_eq!(the_mob(&test).doing, Doing::Idle);
    }
}

#[test]
fn any_harm_takes_a_calm_off_and_none_leaves_it() {
    let mut test = beside_a_mob(CreatureKind::Kobold, 3);
    assert!(calm(&mut test));
    harm(&mut test, Points::ZERO);
    assert!(the_mob(&test).spells.has(CALMED));
    harm(&mut test, Points::whole(1));
    assert!(!the_mob(&test).spells.has(CALMED));
}

#[test]
fn a_mob_at_rest_frightened_runs_away() {
    let mut test = beside_a_mob(CreatureKind::Kobold, 3);
    let population = test.world.populations.0.values_mut().next().unwrap();
    population.mobs[0].doing = Doing::Idle;
    population.due.clear();
    let (before, from) = (the_mob(&test).position, player(&test));
    assert!(lay(&mut test, FRIGHTENED));
    // Again before it has moved gives it no second turn.
    assert!(lay(&mut test, FRIGHTENED));
    let population = test.world.populations.0.values().next().unwrap();
    assert_eq!(population.due.len(), 1);
    super::tests::run(&mut test, 40);
    let after = the_mob(&test).position;
    assert!(
        super::cells_apart(from, after) > super::cells_apart(from, before),
        "{before:?} to {after:?}, from {from:?}"
    );
}

#[test]
fn one_calmed_away_from_its_level_goes_back_to_it() {
    let mut test = beside_a_mob(CreatureKind::Kobold, 3);
    let after = test.client.entity_id();
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    population.due.clear();
    let mob = &mut population.mobs[0];
    mob.way_back.push(super::Hop {
        stairs: mob.position,
        to_level: 9,
        arrives: (0, 0),
    });
    mob.doing = Doing::Going {
        after,
        last_seen: mob.position,
        gap: 1,
    };
    assert!(calm(&mut test));
    assert_eq!(the_mob(&test).doing, Doing::GoingHome { since: tick });
    let population = test.world.populations.0.values_mut().next().unwrap();
    assert_eq!(population.due.len(), 1, "a turn to come");
    // Even at rest there, its level isn't let go of with it away.
    (population.mobs.iter_mut()).for_each(|mob| mob.doing = Doing::Idle);
    assert!(!population.is_settled());
}
