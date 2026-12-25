use shared::bonus::Source;
use shared::chest::{Storage, Stored};
use shared::id::Id;
use shared::inn::UPSTAIRS;
use shared::item::{Item, ItemKind, StackLimits};
use shared::item_form::ItemForm;
use shared::potion::{Liquid, Water};
use shared::protocol::{ClientMessage, ServerMessage, TradeNews};
use shared::spot::Spot;
use shared::vessel::{VesselForm, VesselKind};

use super::super::tests::into_the_inn;
use super::strip_room;
use crate::connections::tests::TestClient;
use crate::storage::{LevelSave, SiteId};

fn bread(id: u128, own: bool) -> Item {
    let mut item = Item::new(Id::for_test(id), ItemKind::Bread);
    item.inn.own = own;
    item
}

fn give(test: &mut TestClient, item: Item) {
    let given = (test.client.inventory).give(item, StackLimits::NONE, &mut crate::ids::new_id);
    assert!(given.is_ok());
}

fn leave(test: &mut TestClient) -> Vec<ServerMessage> {
    assert!(super::super::leave_inn(&mut test.client));
    let answers = test.send(&[]);
    assert!(test.client.character.hall.is_some(), "out in the Hall");
    answers
}

#[test]
fn leaving_takes_the_inns_things_and_leaves_ones_own() {
    let (mut test, _) = into_the_inn();
    give(&mut test, bread(501, true));
    give(&mut test, bread(502, false));
    let box_with = vec![bread(503, true)];
    assert!(crate::connections::hand_to_receive_box(
        &mut test.client,
        box_with
    ));
    let answers = leave(&mut test);
    let has = |id| test.client.inventory.find(Id::for_test(id)).is_some();
    assert!(!has(501) && has(502));
    let emptied = |answer: &ServerMessage| matches!(answer, ServerMessage::Trade(TradeNews::Received(left)) if left.is_empty());
    assert!(answers.iter().any(emptied), "the receive box too");
}

#[test]
fn leaving_ends_what_the_inns_food_did() {
    for inns in [true, false] {
        let (mut test, _) = into_the_inn();
        give(&mut test, bread(501, inns));
        let item = Id::for_test(501);
        test.send(&[ClientMessage::Consume { item }]);
        let eaten = |test: &TestClient| {
            let on = &test.client.sheet.effects.0;
            on.iter()
                .any(|e| e.source == Source::Eaten(ItemKind::Bread))
        };
        assert!(eaten(&test), "eaten");
        leave(&mut test);
        assert_eq!(eaten(&test), !inns);
    }
}

#[test]
fn waking_in_the_inn_keeps_them_until_leaving() {
    let (mut test, _) = into_the_inn();
    give(&mut test, bread(501, true));
    test.client.inn.moving = Some(super::super::InnMove::Wake);
    test.send(&[]);
    let item = Id::for_test(501);
    assert!(test.client.inventory.find(item).is_some());
    leave(&mut test);
    assert!(test.client.inventory.find(item).is_none());
}

#[test]
fn what_is_put_away_in_ones_own_room_goes_too() {
    let (mut test, _) = into_the_inn();
    let character = test.client.character_id.expect("a character");
    let id = SiteId::InnRoom(character);
    assert!(test.world.own_room(id).is_some(), "their own room's copy");
    let room = test.world.site_mut(id).levels.entry(UPSTAIRS).or_default();
    let floor = Spot::middle_of(shared::inn::welcome().start);
    room.ground.entry(floor).or_default().push(bread(501, true));
    leave(&mut test);
    let left = test.client.inn.room.ground.values().flatten();
    assert_eq!(left.filter(|item| item.holds_inns()).count(), 0);
}

#[test]
fn chests_and_bags_keep_all_but_the_inns() {
    let mut room = LevelSave::default();
    let mut chest = Stored::new(Storage::Chest(shared::chest::Chest::Large));
    let mut cup = Item::new(Id::for_test(1), ItemKind::Vessel);
    let form = VesselForm::new(VesselKind::Tankard).full_of(Liquid::Water(Water::Plain));
    cup.form = Some(ItemForm::Vessel(form));
    cup.inn.drink = true;
    chest.put(cup).unwrap();
    chest.put(bread(2, true)).unwrap();
    room.stores.insert((0, 0), chest);
    let left = strip_room(&mut room);
    assert!(left.is_empty());
    let kept: Vec<&Item> = room.stores[&(0, 0)].items().collect();
    assert_eq!(kept.len(), 1);
    assert!(kept[0].vessel().unwrap().is_empty());
}
