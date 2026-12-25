//! A companion's Character panel (companions' home plan PR 8): its sheet
//! told while open, its things changed only in its owner's room at The Way
//! Inn with it there, what it is made to wear locked on, and what is taken
//! back unlocked.

use shared::companion::{CompanionAsk, CompanionKind, CompanionNews, GearPlace, Pay};
use shared::creature::CreatureKind;
use shared::furniture::Furniture;
use shared::id::Id;
use shared::inn::{self, spots};
use shared::item::{ItemKind, Quality, StackLimits};
use shared::item_form::{ItemOrder, make_item};
use shared::protocol::ClientMessage;
use shared::rng::Seed;

use super::tests::{kept, mob, told};
use super::{Rolled, ask, give};
use crate::connections::tests::TestClient;
use crate::ids::new_id;

/// A player in a castle with a hireling beside them, carrying a sword.
fn with_hireling() -> (TestClient, Id, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(11));
    let given = (rolled, CompanionKind::Hireling, "Tom".to_owned());
    let id = give(&mut test.client, &test.world, given, None).expect("given");
    test.client.companions.kept[0].save.companion.pay = Pay::new(40, 0);
    kept(&mut test);
    let order = ItemOrder::plain(ItemKind::Sword, Quality::Common);
    let sword = Id::for_test(900);
    let item = make_item(
        &order,
        CreatureKind::Human,
        sword,
        Seed::new(5),
        None,
        &mut new_id,
    );
    let stand_ins = &mut shared::id::stand_ins();
    (test.client.inventory)
        .give(item, StackLimits::NONE, stand_ins)
        .expect("room for it");
    (test, id, sword)
}

/// Into the inn, up the stairs, into the open tier's own room.
fn to_own_room(test: &mut TestClient) {
    test.send(&[ClientMessage::DevToInn]);
    kept(test);
    let (x, y) = spots::STAIRS;
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    test.send(&[ClientMessage::Up]);
    assert_eq!(test.client.visit.as_ref().unwrap().index(), inn::UPSTAIRS);
    kept(test);
}

/// The sheets told in these answers.
fn sheets(test: &mut TestClient) -> Vec<shared::companion::CompanionSheet> {
    let news = told(&test.send(&[]));
    let sheet = |news: CompanionNews| match news {
        CompanionNews::Sheet(sheet) => Some(*sheet),
        _ => None,
    };
    news.into_iter().filter_map(sheet).collect()
}

fn move_sword(test: &mut TestClient, who: Id, sword: Id, (from, to): (GearPlace, GearPlace)) {
    let ask_it = CompanionAsk::Move {
        who,
        item: sword,
        from,
        to,
    };
    assert!(ask(&mut test.client, &mut test.world, ask_it, 8));
}

#[test]
fn away_from_the_inn_it_is_only_to_look_at() {
    let (mut test, who, sword) = with_hireling();
    assert!(ask(
        &mut test.client,
        &mut test.world,
        CompanionAsk::Look(who),
        5
    ));
    let told = sheets(&mut test);
    let sheet = told.last().expect("its sheet");
    assert_eq!(sheet.who, who);
    assert!(!sheet.editable);
    assert!(sheet.attributes.is_some() && sheet.vitals.is_some());
    move_sword(
        &mut test,
        who,
        sword,
        (GearPlace::Carried(None), GearPlace::Worn),
    );
    assert!(test.client.inventory.find(sword).is_some(), "still carried");
}

#[test]
fn in_its_room_it_wears_what_it_is_given_locked_and_gives_it_back() {
    let (mut test, who, sword) = with_hireling();
    to_own_room(&mut test);
    assert!(mob(&test, who).is_some(), "waiting in the room");
    assert!(ask(
        &mut test.client,
        &mut test.world,
        CompanionAsk::Look(who),
        5
    ));
    assert!(sheets(&mut test).last().expect("its sheet").editable);
    let before = test.client.companions.kept[0].save.companion.morale.value();
    move_sword(
        &mut test,
        who,
        sword,
        (GearPlace::Carried(None), GearPlace::Worn),
    );
    assert!(test.client.inventory.find(sword).is_none(), "given");
    let gear = mob(&test, who)
        .unwrap()
        .companion()
        .unwrap()
        .gear
        .clone()
        .unwrap();
    let worn = gear
        .worn
        .iter()
        .find(|item| item.id == sword)
        .expect("worn");
    assert!(worn.locked, "locked on");
    let saved = test.client.companions.kept[0].save.gear.clone().unwrap();
    assert!(saved.worn.iter().any(|item| item.id == sword), "saved");
    let given = test.client.companions.kept[0].save.companion.morale.value();
    assert!(given >= before);
    move_sword(
        &mut test,
        who,
        sword,
        (GearPlace::Worn, GearPlace::Carried(None)),
    );
    let back = test.client.inventory.find(sword).expect("taken back");
    assert!(!back.locked, "unlocked");
    let taken = test.client.companions.kept[0].save.companion.morale.value();
    assert!(taken <= given);
}

#[test]
fn closed_it_is_told_no_more() {
    let (mut test, who, _) = with_hireling();
    assert!(ask(
        &mut test.client,
        &mut test.world,
        CompanionAsk::Look(who),
        5
    ));
    assert!(!sheets(&mut test).is_empty());
    assert!(ask(
        &mut test.client,
        &mut test.world,
        CompanionAsk::Unlook(who),
        6
    ));
    kept(&mut test);
    assert!(sheets(&mut test).is_empty());
}

#[test]
fn a_move_refused_has_its_panel_and_the_chest_told_again() {
    let (mut test, who, sword) = with_hireling();
    to_own_room(&mut test);
    let look = CompanionAsk::Look(who);
    assert!(ask(&mut test.client, &mut test.world, look, 5));
    assert!(!sheets(&mut test).is_empty());
    assert!(sheets(&mut test).is_empty(), "nothing has changed since");
    // It hasn't got the sword: whatever its owner's grid shows is put right.
    let from = (GearPlace::Pack, GearPlace::Carried(None));
    move_sword(&mut test, who, sword, from);
    assert_eq!(sheets(&mut test).len(), 1);
    // Nor has the chest.
    let level = inn::level(inn::UPSTAIRS).unwrap().level;
    let chest = (level.furniture())
        .find(|piece| matches!(piece.furniture, Furniture::Chest { .. }))
        .expect("a chest upstairs")
        .at;
    test.world.bench_changes.clear();
    move_sword(
        &mut test,
        who,
        sword,
        (GearPlace::Chest(chest), GearPlace::Pack),
    );
    let again = test.world.bench_changes.iter();
    assert_eq!(again.filter(|(.., at)| *at == chest).count(), 1);
}
