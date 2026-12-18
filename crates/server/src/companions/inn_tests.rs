//! Companions kept at The Way Inn (companions plan PR 5): left there in a
//! free bed or basket and called back, only at the inn; seen in their room
//! by their owner alone; owning one more kept there, or refused.

use shared::companion::{CompanionAsk, CompanionKind, CompanionNews, CompanionRefusal};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::inn::{self, KeptSpots, spots};
use shared::protocol::ClientMessage;
use shared::rng::Seed;

use super::tests::{kept, mob, told};
use super::{Rolled, ask, give};
use crate::connections::tests::TestClient;

/// Gives the player a companion of `kind`, checked against a group of 6 if
/// `check`.
fn given(test: &mut TestClient, kind: CompanionKind, check: bool) -> Result<Id, CompanionRefusal> {
    let creature = match kind {
        CompanionKind::Pet => CreatureKind::Wolf,
        _ => CreatureKind::Human,
    };
    let rolled = Rolled::new(creature, Seed::new(7));
    let size = check.then_some(6);
    give(
        &mut test.client,
        &test.world,
        (rolled, kind, "Tom".into()),
        size,
    )
}

/// Asks, and what the player is told of it.
fn asked(test: &mut TestClient, what: CompanionAsk) -> Vec<CompanionNews> {
    assert!(ask(&mut test.client, &mut test.world, what, 6));
    told(&test.send(&[]))
}

fn at_inn(test: &TestClient, id: Id) -> bool {
    let kept = test.client.companions.kept.iter();
    kept.map(|kept| &kept.save)
        .find(|save| save.companion.id == id)
        .is_some_and(|save| save.at_inn)
}

/// Into the inn's ground floor.
fn into_inn(test: &mut TestClient) {
    test.send(&[ClientMessage::DevToInn]);
    assert!(test.client.visit.as_ref().unwrap().id().is_inn());
}

/// Up the stairs, into the open tier's own room.
fn upstairs(test: &mut TestClient) {
    let (x, y) = spots::STAIRS;
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    test.send(&[ClientMessage::Up]);
    assert_eq!(test.client.visit.as_ref().unwrap().index(), inn::UPSTAIRS);
}

#[test]
fn a_hireling_is_left_in_a_bed_at_the_inn_and_called_back() {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let id = given(&mut test, CompanionKind::Hireling, false).unwrap();
    kept(&mut test);
    test.send(&[]);
    // Only at the inn.
    let news = asked(&mut test, CompanionAsk::Leave(id));
    assert_eq!(news, [CompanionNews::Refused(CompanionRefusal::NotAtInn)]);
    into_inn(&mut test);
    kept(&mut test);
    // Told it waits (companions' home plan PR 1).
    test.send(&[]);
    let news = asked(&mut test, CompanionAsk::Leave(id));
    assert!(matches!(&news[..], [CompanionNews::Changed(one)] if !one.with_you));
    assert!(at_inn(&test, id));
    // Downstairs it is nowhere; upstairs it is by its bed, seen by its owner
    // alone, staying where it is told.
    kept(&mut test);
    assert!(test.world.escortee_at(id).is_none());
    upstairs(&mut test);
    kept(&mut test);
    let me = test.client.entity_id();
    let there = mob(&test, id).expect("in the room");
    assert_eq!(there.seen_by, Some(me));
    let level = inn::level(inn::UPSTAIRS).unwrap().level;
    let spots = KeptSpots::of(&level, &inn::own_furniture(Default::default(), &[]));
    assert_eq!(there.position, spots.beds[0]);
    // Called, it is with them again, waiting in the room while they are at
    // the inn (companions' home plan PR 1): off its bed, still seen by them
    // alone, staying where it is told.
    let news = asked(&mut test, CompanionAsk::Call(id));
    assert!(matches!(&news[..], [CompanionNews::Changed(one)] if one.with_you && one.waiting));
    kept(&mut test);
    let there = mob(&test, id).expect("still on the level");
    assert_eq!(there.seen_by, Some(me));
    assert!(there.companion().unwrap().kept);
}

#[test]
fn a_pet_needs_a_basket_to_be_left() {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let id = given(&mut test, CompanionKind::Pet, false).unwrap();
    into_inn(&mut test);
    test.send(&[]);
    let news = asked(&mut test, CompanionAsk::Leave(id));
    assert_eq!(news, [CompanionNews::Refused(CompanionRefusal::NoPetBed)]);
    assert!(!at_inn(&test, id));
}

#[test]
fn owning_more_than_with_you_and_beds_is_refused() {
    let mut test = TestClient::new();
    test.enter_a_castle();
    // Animals allows one pet with you, and there is no basket.
    assert!(given(&mut test, CompanionKind::Pet, true).is_ok());
    let refused = given(&mut test, CompanionKind::Pet, true);
    assert_eq!(refused, Err(CompanionRefusal::NoRoomForPet));
    // Leading allows one hireling with you, and the room has two beds.
    let first = given(&mut test, CompanionKind::Hireling, true).unwrap();
    let second = given(&mut test, CompanionKind::Hireling, true).unwrap();
    let third = given(&mut test, CompanionKind::Hireling, true).unwrap();
    assert!(!at_inn(&test, first) && at_inn(&test, second) && at_inn(&test, third));
    let refused = given(&mut test, CompanionKind::Hireling, true);
    assert_eq!(refused, Err(CompanionRefusal::NoRoomForHireling));
    // Calling the kept one back is refused while the other is with them.
    into_inn(&mut test);
    test.send(&[]);
    let news = asked(&mut test, CompanionAsk::Call(second));
    assert_eq!(
        news,
        [CompanionNews::Refused(CompanionRefusal::TooManyHirelings {
            most: 1
        })]
    );
}
