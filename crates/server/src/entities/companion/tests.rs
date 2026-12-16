//! A companion as a mob: a friend to its owner and never harmed by them,
//! following them, standing by them against whoever goes for them by its
//! stance, and knocked out at no Health until it has a quarter back.

use shared::companion::{CompanionKind, Stance};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::CharacterId;
use shared::sheet::Feeling;
use shared::vitals::{Points, Vital};

use super::super::choice::Choice;
use super::super::tests::{beside_a_mob, player, run, the_mob};
use super::super::{Harmer, cells_apart, harm_mob};
use super::Tie;
use super::follow::FOLLOW_GAP;
use super::knocked::GET_UP_PER_MILLE;
use crate::combat::health_left;
use crate::connections::tests::TestClient;
use crate::storage::SiteId;

/// A player with a wolf of theirs `apart` cells east, as a companion in
/// this `stance`.
fn with_wolf(apart: i64, stance: Stance) -> TestClient {
    let mut test = beside_a_mob(CreatureKind::Wolf, apart);
    let owner = test.client.entity_id();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let wolf = &mut population.mobs[0];
    wolf.companion = Some(Tie::new(owner, CompanionKind::Pet, "Rex".into(), stance));
    wolf.band = super::made::owners_band(owner);
    test
}

fn place(test: &TestClient) -> (SiteId, u32) {
    *test.world.populations.0.keys().next().unwrap()
}

/// `who` harms mob `id` by `harm` whole points, as a blow.
fn harm(test: &mut TestClient, id: Id, who: Id, harm: u32) -> bool {
    let by = Harmer {
        id: who,
        position: player(test),
        kind: CreatureKind::Human,
        member: None,
        struck: None,
        critical: false,
        how: shared::combat::HarmKind::Blow,
    };
    let (place, tick) = (place(test), test.world.action_clock.ticks());
    harm_mob(
        &mut test.world,
        (place, place.1),
        id,
        Points::whole(harm),
        by,
        tick,
    )
    .is_some()
}

#[test]
fn a_companion_is_a_friend_to_its_owner_and_never_harmed_by_them() {
    let mut test = with_wolf(3, Stance::Follow);
    let owner = test.client.entity_id();
    let wolf = the_mob(&test);
    let kind = test.client.inventory.creature;
    assert_eq!(
        wolf.feeling_shown(kind, Some(&CharacterId(owner))),
        Feeling::Friendly
    );
    // A stranger is nothing to it until they harm it.
    let stranger = CharacterId(Id::for_test(99));
    assert_eq!(wolf.feeling_shown(kind, Some(&stranger)), Feeling::None);
    let health = wolf.health(test.world.action_clock.ticks());
    assert!(!harm(&mut test, wolf.id, owner, 5));
    assert_eq!(
        the_mob(&test).health(test.world.action_clock.ticks()),
        health
    );
}

#[test]
fn it_follows_its_owner() {
    let mut test = with_wolf(6, Stance::Follow);
    run(&mut test, 100);
    let wolf = the_mob(&test);
    assert!(
        cells_apart(wolf.position, player(&test)) <= FOLLOW_GAP,
        "{:?}",
        wolf.position
    );
}

/// A goblin beside the player going for them, as mob 1.
fn goblin_going_for_the_owner(test: &mut TestClient) -> Id {
    let owner = test.client.entity_id();
    let (x, y) = player(test);
    let population = test.world.populations.0.values_mut().next().unwrap();
    let goblin = population.remake_for_test(1, CreatureKind::Goblin, (x + 1, y));
    goblin.target = Some(owner);
    goblin.id
}

#[test]
fn it_stands_by_its_owner_against_a_mob_going_for_them() {
    let mut test = with_wolf(3, Stance::Follow);
    let goblin = goblin_going_for_the_owner(&mut test);
    run(&mut test, 1);
    assert!(the_mob(&test).foes.fights.contains(&goblin));
    run(&mut test, 5);
    assert_eq!(the_mob(&test).scores.chosen, Some(Choice::Attack(goblin)));
}

#[test]
fn passive_it_only_keeps_away() {
    let mut test = with_wolf(3, Stance::Passive);
    let goblin = goblin_going_for_the_owner(&mut test);
    run(&mut test, 1);
    let wolf = the_mob(&test);
    assert!(wolf.foes.fights.is_empty());
    assert!(wolf.foes.hunters.contains(&goblin));
}

#[test]
fn knocked_out_at_no_health_it_lies_there_until_it_has_a_quarter_back() {
    let mut test = with_wolf(3, Stance::Follow);
    let wolf = the_mob(&test);
    let stranger = Id::for_test(99);
    assert!(harm(&mut test, wolf.id, stranger, 10_000));
    let down = the_mob(&test);
    assert_eq!(down.id, wolf.id, "still there, not killed");
    assert!(down.knocked_out());
    // Lying there, nobody harms it any more, and it does nothing.
    assert!(!harm(&mut test, wolf.id, stranger, 1));
    run(&mut test, 20);
    assert_eq!(the_mob(&test).position, down.position);
    assert!(
        test.world
            .get_companions_up(test.world.action_clock.ticks())
            .is_empty()
    );
    // Healed to a quarter, it gets up, shaken.
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let lying = &mut population.mobs[0];
    let most = lying.limits();
    lying
        .vitals
        .restore(Vital::Health, Points::whole(1_000), most, tick);
    assert!(health_left(&lying.vitals, most, tick) >= GET_UP_PER_MILLE);
    assert_eq!(test.world.get_companions_up(tick), vec![wolf.id]);
    let up = the_mob(&test);
    assert!(!up.knocked_out());
    assert!(up.companion().unwrap().shaken.is_some());
}
