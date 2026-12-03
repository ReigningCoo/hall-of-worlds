use shared::door::Side;
use shared::furniture::{ChairStyle, Furniture};
use shared::inn::{self, OPEN_TIER, may_place, spots};
use shared::item::{ItemKind, Quality};
use shared::item_form::RollRequest;
use shared::protocol::{BenchAsk, ClientMessage, DevGive, FurnitureAsk};
use shared::spot::Spot;

use crate::connections::tests::TestClient;
use crate::storage::SiteId;

const STOOL: Furniture = Furniture::Chair {
    style: ChairStyle::Stool,
    arms: false,
};

fn stool() -> ClientMessage {
    ClientMessage::DevGiveItem(DevGive {
        kind: ItemKind::Chair,
        size: None,
        magical: false,
        quality: Quality::Common,
        set: false,
        favour: None,
        seed: Some(1),
        count: 1,
        identical: true,
        request: RollRequest {
            furniture: Some(STOOL),
            ..RollRequest::NONE
        },
        herb: None,
        to: None,
    })
}

/// Into the inn, up the stairs, and into the open tier's own room, at its
/// first free cell inside the door.
fn in_own_room(test: &mut TestClient) {
    test.send(&[ClientMessage::DevToInn]);
    let visit = test.client.visit.as_mut().expect("in the inn");
    visit.position = Spot::middle_of(spots::STAIRS);
    test.send(&[ClientMessage::Up]);
    let room = inn::own_rooms()[0];
    assert_eq!(room.tier, OPEN_TIER);
    let inside = [Side::North, Side::East, Side::South, Side::West]
        .map(|side| side.beside(room.door))
        .into_iter()
        .find(|&(x, y)| room.rect.contains(x, y))
        .expect("a cell inside the door");
    test.send(&[ClientMessage::DevTeleport {
        x: inside.0,
        y: inside.1,
    }]);
}

/// A cell of the room a stool may go on, as the client would find it.
fn free_cell(test: &TestClient) -> (i64, i64) {
    let visit = test.client.visit.as_ref().unwrap();
    let rect = inn::own_rooms()[0].rect;
    let stool_at = |at| {
        let piece = shared::furniture::Piece {
            at,
            size: (1, 1),
            facing: Side::South,
            material: shared::furniture::Material::Wood(shared::furniture::Wood::Oak),
            furniture: STOOL,
        };
        may_place(&visit.level.level, inn::UPSTAIRS, OPEN_TIER, &piece).is_ok()
    };
    (rect.y..rect.y + rect.height)
        .flat_map(|y| (rect.x..rect.x + rect.width).map(move |x| (x, y)))
        .rev()
        .find(|&at| stool_at(at))
        .expect("somewhere for a stool")
}

fn ask(test: &mut TestClient, ask: FurnitureAsk) {
    test.send(&[ClientMessage::Bench(BenchAsk::Own(ask))]);
}

fn own_id(test: &TestClient) -> SiteId {
    SiteId::InnRoom(test.client.character_id.unwrap())
}

#[test]
fn a_stool_is_put_down_kept_and_taken_back() {
    let mut test = TestClient::new();
    in_own_room(&mut test);
    test.send(&[stool()]);
    let item = test.client.inventory.items[0].item.id;
    let at = free_cell(&test);
    let facing = Side::South;
    ask(&mut test, FurnitureAsk::Place { item, at, facing });
    assert!(test.client.inventory.items.is_empty(), "put down");
    let level = &test.client.visit.as_ref().unwrap().level.level;
    assert_eq!(
        level.furniture_at(at.0, at.1).map(|p| p.furniture),
        Some(STOOL)
    );
    let own = test.world.own_room(own_id(&test)).expect("kept");
    assert_eq!(own.placed.len(), 1);
    assert_eq!(own.placed[0].item.id, item);

    // Out and back in: still there.
    assert!(super::super::leave_inn(&mut test.client));
    test.send(&[]);
    assert_eq!(test.client.inn.room.placed.len(), 1);
    in_own_room(&mut test);
    let level = &test.client.visit.as_ref().unwrap().level.level;
    assert!(level.furniture_at(at.0, at.1).is_some(), "there again");

    // Taken back whole.
    ask(&mut test, FurnitureAsk::Lift { at });
    assert_eq!(test.client.inventory.items[0].item.id, item);
    let level = &test.client.visit.as_ref().unwrap().level.level;
    assert!(level.furniture_at(at.0, at.1).is_none());
    let own = test.world.own_room(own_id(&test)).unwrap();
    assert!(own.placed.is_empty());
}

#[test]
fn the_rooms_own_furniture_is_never_taken() {
    let mut test = TestClient::new();
    in_own_room(&mut test);
    let room = inn::own_rooms()[0].rect;
    let level = &test.client.visit.as_ref().unwrap().level.level;
    let bed = (level.furniture())
        .find(|piece| room.contains(piece.at.0, piece.at.1))
        .map(|piece| piece.at)
        .expect("the room's bed");
    ask(&mut test, FurnitureAsk::Lift { at: bed });
    assert!(test.client.inventory.items.is_empty());
    let level = &test.client.visit.as_ref().unwrap().level.level;
    assert!(level.furniture_at(bed.0, bed.1).is_some());
}

#[test]
fn not_outside_the_room_nor_where_it_does_not_fit() {
    let mut test = TestClient::new();
    in_own_room(&mut test);
    test.send(&[stool()]);
    let item = test.client.inventory.items[0].item.id;
    let room = inn::own_rooms()[0];
    let facing = Side::South;
    ask(
        &mut test,
        FurnitureAsk::Place {
            item,
            at: room.door,
            facing,
        },
    );
    let wall = (room.rect.x - 1, room.rect.y);
    ask(
        &mut test,
        FurnitureAsk::Place {
            item,
            at: wall,
            facing,
        },
    );
    assert_eq!(test.client.inventory.items.len(), 1, "still carried");
}
