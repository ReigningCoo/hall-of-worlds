use shared::door::Swing;
use shared::inn::{self, OwnRoom, RoomTiers, spots};
use shared::protocol::{ClientMessage, DoorAsk, ServerMessage};
use shared::spot::Spot;

use super::barred;
use crate::connections::tests::TestClient;

/// Tier 2's own room.
fn tier_two() -> OwnRoom {
    let rooms = inn::own_rooms();
    *rooms.iter().find(|room| room.tier == 2).expect("tier 2")
}

/// The corridor cell before a room's door, and the room's cell behind it.
fn either_side(room: &OwnRoom) -> ((i64, i64), (i64, i64)) {
    let (x, y) = room.door;
    let sides = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
    let inside = *sides
        .iter()
        .find(|&&(x, y)| room.rect.contains(x, y))
        .unwrap();
    let outside = (2 * x - inside.0, 2 * y - inside.1);
    (outside, inside)
}

/// Upstairs in the inn, before tier 2's door.
fn before_tier_two() -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevToInn]);
    let visit = test.client.visit.as_mut().expect("in the inn");
    visit.position = Spot::middle_of(spots::STAIRS);
    test.send(&[ClientMessage::Up]);
    let (outside, _) = either_side(&tier_two());
    test.send(&[ClientMessage::DevTeleport {
        x: outside.0,
        y: outside.1,
    }]);
    assert_eq!(test.client.visit.as_ref().unwrap().position(), outside);
    test
}

fn open_door(test: &mut TestClient) -> Vec<ServerMessage> {
    let (x, y) = tier_two().door;
    test.send(&[ClientMessage::Door(DoorAsk::Open { x, y })])
}

fn swing(test: &TestClient) -> Option<Swing> {
    let (x, y) = tier_two().door;
    test.client.visit.as_ref().unwrap().level.level.swing(x, y)
}

#[test]
fn a_tier_not_bought_stays_locked_and_barred() {
    let mut test = before_tier_two();
    let answers = open_door(&mut test);
    assert!(
        answers
            .iter()
            .any(|answer| matches!(answer, ServerMessage::DoorRefused { locked: true, .. }))
    );
    assert_eq!(swing(&test), Some(Swing::Closed));
    let (_, inside) = either_side(&tier_two());
    assert!(barred(&test.client, inside));
}

#[test]
fn a_bought_tier_opens_for_its_owner_and_locks_again_when_shut() {
    let mut test = before_tier_two();
    test.client.inn.tiers = RoomTiers::default().with(2);
    open_door(&mut test);
    assert!(matches!(swing(&test), Some(Swing::Open(_))));
    let (outside, inside) = either_side(&tier_two());
    assert!(!barred(&test.client, inside));
    test.walk_to(inside);
    assert_eq!(test.client.visit.as_ref().unwrap().position(), inside);

    // Back out and shut: locked again, for everyone else.
    test.walk_to(outside);
    test.send(&[ClientMessage::Door(DoorAsk::CloseNear)]);
    assert_eq!(swing(&test), Some(Swing::Closed));
    let (x, y) = tier_two().door;
    assert!(
        test.client
            .visit
            .as_ref()
            .unwrap()
            .level
            .level
            .is_locked(x, y)
    );
}

#[test]
fn nobody_steps_into_a_room_they_havent_through_a_door_left_open() {
    let mut test = before_tier_two();
    test.client.inn.tiers = RoomTiers::default().with(2);
    open_door(&mut test);
    test.client.inn.tiers = RoomTiers::default();
    let (_, inside) = either_side(&tier_two());
    test.walk_to(inside);
    // As far as the doorway, never in.
    let at = test.client.visit.as_ref().unwrap().position();
    assert_eq!(at, tier_two().door);
}
