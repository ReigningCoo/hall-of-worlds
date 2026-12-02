//! Shields set on the ground and taken up (shields plan PR 8): each a 2 s
//! wind-up, no shield guarding meanwhile, called off by moving.

use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{ItemKind, Quality, StackLimits};
use shared::item_form::{ItemOrder, make_item};
use shared::protocol::{ClientMessage, ServerMessage, ShieldNews};
use shared::rng::Seed;
use shared::shield::{PLACING_TICKS, PlacedShield};
use shared::spot::Spot;
use shared::wear::WearAt;

use super::cancel_ability;
use super::tests::{beside, run};
use crate::connections::tests::TestClient;

fn shield_id() -> Id {
    Id::for_test(7)
}

/// A player in a castle holding a shield.
fn holding_a_shield() -> TestClient {
    let (mut test, _) = beside(CreatureKind::Kobold);
    let order = ItemOrder::plain(ItemKind::Shield, Quality::Common);
    let mut new_id = || Id::for_test(1007);
    let shield = make_item(
        &order,
        CreatureKind::Human,
        shield_id(),
        Seed::new(1),
        None,
        &mut new_id,
    );
    let inventory = &mut test.client.inventory;
    let stand_ins = &mut shared::id::stand_ins();
    inventory
        .give(shield, StackLimits::NONE, stand_ins)
        .unwrap();
    inventory.wear(shield_id()).unwrap();
    test
}

fn held(test: &TestClient) -> bool {
    (test.client.inventory.worn.iter()).any(|item| item.id == shield_id() && item.is_held())
}

/// The shields standing on the player's level.
fn standing(test: &mut TestClient) -> Vec<(Spot, PlacedShield)> {
    let visit = test.client.visit.as_ref().unwrap();
    let place = (visit.ground_site(), visit.index());
    crate::ground::placed_on(&mut test.world, place)
}

fn started(answers: &[ServerMessage]) -> bool {
    answers.iter().any(|answer| {
        matches!(
            answer,
            ServerMessage::Shield(ShieldNews::Started { item, .. }) if *item == shield_id()
        )
    })
}

#[test]
fn dropping_a_held_shield_sets_it_standing_after_two_seconds() {
    let mut test = holding_a_shield();
    let answers = test.send(&[ClientMessage::DropItem { item: shield_id() }]);
    assert!(started(&answers));
    assert!(held(&test), "still in the hand while it is set down");
    assert!(
        test.client.fighter().wielded.shield.is_none(),
        "no guard meanwhile"
    );
    run(&mut test, PLACING_TICKS + 1, false);
    assert!(!held(&test));
    let at = test.client.visit.as_ref().unwrap().spot();
    let placed = standing(&mut test);
    assert_eq!(placed.len(), 1);
    let (spot, shield) = placed[0];
    assert_eq!(shield.heading, test.client.heading);
    assert!(spot != at, "set in front of them");
}

#[test]
fn moving_calls_it_off_and_the_shield_stays_held() {
    let mut test = holding_a_shield();
    test.send(&[ClientMessage::DropItem { item: shield_id() }]);
    assert!(cancel_ability(&mut test.client, &test.world));
    run(&mut test, PLACING_TICKS + 1, false);
    assert!(held(&test));
    assert!(standing(&mut test).is_empty());
    assert!(test.client.fighter().wielded.shield.is_some());
}

#[test]
fn taking_one_up_takes_two_seconds_too() {
    let mut test = holding_a_shield();
    test.send(&[ClientMessage::DropItem { item: shield_id() }]);
    run(&mut test, PLACING_TICKS + 1, false);
    let wear = ClientMessage::WearFromGround {
        item: shield_id(),
        at: WearAt::Usual,
    };
    let answers = test.send(&[wear]);
    assert!(started(&answers));
    assert!(!held(&test));
    run(&mut test, PLACING_TICKS + 1, false);
    assert!(held(&test), "back in the hand");
    assert!(standing(&mut test).is_empty());
    let back = test
        .client
        .inventory
        .worn
        .iter()
        .find(|item| item.id == shield_id());
    assert_eq!(back.and_then(|item| item.placed_heading()), None);
}

#[test]
fn nothing_else_dropped_joins_a_shield_standing_alone() {
    let mut test = holding_a_shield();
    test.send(&[ClientMessage::DropItem { item: shield_id() }]);
    run(&mut test, PLACING_TICKS + 1, false);
    let order = ItemOrder::plain(ItemKind::Ring, Quality::Common);
    let mut new_id = || Id::for_test(1008);
    let apple = make_item(
        &order,
        CreatureKind::Human,
        Id::for_test(8),
        Seed::new(2),
        None,
        &mut new_id,
    );
    let stand_ins = &mut shared::id::stand_ins();
    (test.client.inventory)
        .give(apple, StackLimits::NONE, stand_ins)
        .unwrap();
    test.send(&[ClientMessage::DropItem {
        item: Id::for_test(8),
    }]);
    let visit = test.client.visit.as_ref().unwrap();
    let (site, index) = (visit.ground_site(), visit.index());
    let ground = &test.world.site(site).levels[&index].ground;
    let with_shield = ground
        .values()
        .find(|pile| pile.iter().any(|item| item.id == shield_id()));
    assert_eq!(with_shield.map(Vec::len), Some(1), "the ring lies apart");
}
