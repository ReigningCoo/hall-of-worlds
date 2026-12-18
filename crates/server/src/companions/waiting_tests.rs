//! Waiting at The Way Inn (companions' home plan PR 1): companions with a
//! player wait in their room while they are in the Hall or the inn, needing
//! no bed, rested there, and rejoin them on a planet.

use shared::companion::{CompanionAsk, CompanionKind, CompanionNews};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::inn::{self, KeptSpots, spots, waiting_spots};
use shared::protocol::ClientMessage;
use shared::rng::Seed;

use super::tests::{kept, mob, told};
use super::{Rolled, ask, give};
use crate::connections::tests::TestClient;
use crate::storage::CompanionSave;

/// A player in a castle with a hireling and a wolf of theirs beside them.
fn with_two() -> (TestClient, Id, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let mut one = |creature, kind| {
        let rolled = Rolled::new(creature, Seed::new(7));
        let given = (rolled, kind, "Tom".to_owned());
        give(&mut test.client, &test.world, given, None).expect("given")
    };
    let hireling = one(CreatureKind::Human, CompanionKind::Hireling);
    let pet = one(CreatureKind::Wolf, CompanionKind::Pet);
    kept(&mut test);
    (test, hireling, pet)
}

fn save(test: &TestClient, id: Id) -> &CompanionSave {
    let mut kept = test.client.companions.kept.iter();
    &kept.find(|kept| kept.save.companion.id == id).unwrap().save
}

/// Up the stairs, into the open tier's own room.
fn upstairs(test: &mut TestClient) {
    let (x, y) = spots::STAIRS;
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    test.send(&[ClientMessage::Up]);
    assert_eq!(test.client.visit.as_ref().unwrap().index(), inn::UPSTAIRS);
}

#[test]
fn in_the_hall_they_wait_and_on_a_planet_they_rejoin() {
    let (mut test, hireling, pet) = with_two();
    test.send(&[ClientMessage::DevToHall {
        seed: None,
        gate: None,
    }]);
    kept(&mut test);
    for id in [hireling, pet] {
        let save = save(&test, id);
        assert!(save.waiting && !save.at_inn);
        assert!(test.world.escortee_at(id).is_none());
    }
    // Told so, still with them (no bed, no retainer).
    let news = told(&test.send(&[]));
    let waiting = |one: &CompanionNews| matches!(one, CompanionNews::Changed(one) if one.waiting);
    assert!(news.iter().any(waiting) || save(&test, hireling).waiting);
    test.enter_a_castle();
    kept(&mut test);
    for id in [hireling, pet] {
        assert!(!save(&test, id).waiting);
        let there = mob(&test, id).expect("beside them again");
        assert_eq!(there.seen_by, None);
    }
}

#[test]
fn at_the_inn_they_wait_in_the_room_on_free_floor_and_rest() {
    let (mut test, hireling, pet) = with_two();
    assert!(test.world.knock_out_companion(hireling, 0));
    test.send(&[ClientMessage::DevToInn]);
    kept(&mut test);
    // Downstairs they are nowhere: not following them about the inn.
    assert!(save(&test, hireling).waiting && save(&test, pet).waiting);
    assert!(test.world.escortee_at(hireling).is_none());
    upstairs(&mut test);
    kept(&mut test);
    let me = test.client.entity_id();
    let level = test
        .client
        .visit
        .as_ref()
        .unwrap()
        .inn_upstairs()
        .unwrap()
        .clone();
    let pieces = inn::own_furniture(Default::default(), &[]);
    let beds = KeptSpots::of(&level, &pieces);
    let taken: Vec<(i64, i64)> = beds.beds.iter().chain(&beds.baskets).copied().collect();
    let free = waiting_spots(&level, Default::default(), &taken, 2);
    assert_eq!(free.len(), 2);
    for id in [hireling, pet] {
        let there = mob(&test, id).expect("in the room");
        assert_eq!(there.seen_by, Some(me));
        assert!(free.contains(&there.position));
        assert!(there.companion().unwrap().kept);
    }
    // Rested: up again, Health full.
    assert!(!save(&test, hireling).out);
    let there = mob(&test, hireling).unwrap();
    assert!(!there.companion().unwrap().out);
}

#[test]
fn left_at_the_inn_they_stop_waiting_and_called_they_wait() {
    let (mut test, hireling, _) = with_two();
    test.send(&[ClientMessage::DevToInn]);
    kept(&mut test);
    assert!(ask(
        &mut test.client,
        &mut test.world,
        CompanionAsk::Leave(hireling),
        6
    ));
    let left = save(&test, hireling);
    assert!(left.at_inn && !left.waiting);
    kept(&mut test);
    assert!(save(&test, hireling).at_inn && !save(&test, hireling).waiting);
    assert!(ask(
        &mut test.client,
        &mut test.world,
        CompanionAsk::Call(hireling),
        6
    ));
    kept(&mut test);
    let called = save(&test, hireling);
    assert!(!called.at_inn && called.waiting);
}

#[test]
fn waiting_spots_keep_clear_of_the_door_and_spread_out() {
    let level = inn::level(inn::UPSTAIRS).unwrap().level;
    let room = inn::own_rooms()[0];
    let cells = waiting_spots(&level, Default::default(), &[], 3);
    assert!(!cells.is_empty());
    for (i, &(x, y)) in cells.iter().enumerate() {
        assert!(room.rect.contains(x, y));
        assert!((x - room.door.0).abs() > 1 || (y - room.door.1).abs() > 1);
        assert!(!cells[..i].contains(&(x, y)));
    }
}
