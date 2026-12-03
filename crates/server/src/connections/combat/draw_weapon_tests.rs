//! Draw Weapon through a connected client (leatherwork plan PR 2): the sword
//! in a scabbard hung at the belt drawn into a hand and put back, nothing
//! done with nothing hung.

use shared::ability::Ability;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Holder, Item, ItemKind, Quality, Rotation, StackLimits};
use shared::item_form::{ItemForm, ItemOrder, make_item};
use shared::protocol::ClientMessage;
use shared::rng::Seed;
use shared::sheath::sheath_for;

use crate::connections::tests::TestClient;

const DRAW: ClientMessage = ClientMessage::UseAbility {
    ability: Ability::DrawWeapon,
    target: None,
};

fn sword_id() -> Id {
    Id::for_test(702)
}

fn scabbard_id() -> Id {
    Id::for_test(703)
}

/// Gives the player a belt worn, and a sword (`sword_id`) in a scabbard made for
/// it (`scabbard_id`) hung there, and what hanging it teaches.
fn hang_a_sword(test: &mut TestClient) {
    let order = ItemOrder::plain(ItemKind::Sword, Quality::Common);
    let mut new_id = || Id::for_test(1007);
    let (sword, made) = (1..)
        .find_map(|n| {
            let sword = make_item(
                &order,
                CreatureKind::Human,
                sword_id(),
                Seed::new(n),
                None,
                &mut new_id,
            );
            let made = sheath_for(&mut Seed::new(n).rng(), &sword, Quality::Common)?;
            Some((sword, made))
        })
        .unwrap();
    let mut scabbard = Item::new(scabbard_id(), ItemKind::Scabbard);
    scabbard.form = Some(ItemForm::Sheath(made));
    let mut belt = Item::new(Id::for_test(701), ItemKind::Belt);
    belt.quality = Some(Quality::Common);
    let inventory = &mut test.client.inventory;
    for item in [belt, sword, scabbard] {
        let stand_ins = &mut shared::id::stand_ins();
        inventory.give(item, StackLimits::NONE, stand_ins).unwrap();
    }
    inventory.wear(Id::for_test(701)).unwrap();
    let inside = Holder::Inside(scabbard_id());
    inventory
        .move_item(sword_id(), inside, 0, 0, Rotation::None)
        .unwrap();
    inventory.tie_bag(scabbard_id(), 0).unwrap();
    let learned = &mut test.client.sheet.abilities;
    assert!(learned.learn_from(&test.client.inventory));
}

fn holds_sword(test: &TestClient) -> bool {
    (test.client.inventory.worn.iter()).any(|item| item.id == sword_id() && item.is_held())
}

#[test]
fn the_sword_is_drawn_and_put_back() {
    let mut test = TestClient::new();
    hang_a_sword(&mut test);
    test.send(&[DRAW]);
    assert!(holds_sword(&test), "drawn");
    // Once its quick cost is paid, the next goes back.
    test.client.energy = Default::default();
    test.send(&[DRAW]);
    assert!(!holds_sword(&test), "put back");
    assert!(test.client.inventory.is_sheathed(sword_id()));
}

#[test]
fn nothing_is_drawn_with_nothing_hung() {
    let mut test = TestClient::new();
    test.client.sheet.abilities.learn(Ability::DrawWeapon);
    let before = test.client.inventory.clone();
    test.send(&[DRAW]);
    assert_eq!(test.client.inventory, before);
}
