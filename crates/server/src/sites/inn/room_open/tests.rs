use shared::inn::{self, InnRoom, RoomTiers, spots};
use shared::spot::Spot;

use super::*;
use crate::connections::tests::TestClient;
use crate::sites::arrive_again;

/// Where a client with own room `tiers` is, coming back to where they were
/// upstairs in the first room of `kind`.
fn back_in(kind: RoomKind, tiers: RoomTiers) -> ((i64, i64), InnRoom) {
    let mut rooms = rooms(inn::UPSTAIRS).into_iter();
    let room = rooms.find(|room| room.kind == kind).expect("such a room");
    let mut test = TestClient::new();
    test.client.inn.tiers = tiers;
    test.send(&[shared::protocol::ClientMessage::DevToInn]);
    let visit = test.client.visit.as_mut().expect("in the inn");
    visit.position = Spot::middle_of(spots::STAIRS);
    test.send(&[shared::protocol::ClientMessage::Up]);
    let visit = test.client.visit.as_mut().expect("upstairs");
    let level = &visit.level.level;
    let mut cells = room.rects.iter().flat_map(|rect| {
        let xs = move |y| (rect.x..rect.x + rect.width).map(move |x| (x, y));
        (rect.y..rect.y + rect.height).flat_map(xs)
    });
    let free = cells.find(|&(x, y)| level.is_walkable(x, y));
    visit.position = Spot::middle_of(free.expect("room to stand"));
    assert!(arrive_again(&mut test.client, &mut test.world));
    let position = test.client.visit.as_ref().expect("still there").position();
    (position, room)
}

#[test]
fn nobody_comes_back_into_a_room_locked_to_them() {
    let none = RoomTiers::default();
    for kind in [
        RoomKind::Spare,
        RoomKind::Bedroom { tier: 1 },
        RoomKind::OwnRoom { tier: 2 },
    ] {
        let (position, _) = back_in(kind, none);
        assert_eq!(position, spots::STAIRS, "{kind:?}");
    }
}

#[test]
fn a_characters_own_room_is_where_they_come_back() {
    for (tier, tiers) in [(1, RoomTiers::default()), (2, RoomTiers::default().with(2))] {
        let (position, room) = back_in(RoomKind::OwnRoom { tier }, tiers);
        assert!(room.contains(position.0, position.1), "tier {tier}");
    }
}
