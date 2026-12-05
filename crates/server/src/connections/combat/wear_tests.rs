//! Combat wear on the server (durability plan PR 3): a player's sword wears
//! by the blows it lands, and their armour by the blows it takes.

use shared::ability::Ability;
use shared::creature::CreatureKind;
use shared::durability::FULL;
use shared::id::Id;
use shared::item::{Item, ItemKind, StackLimits};
use shared::item_form::give_form;
use shared::protocol::{ClientMessage, ServerMessage};

use super::tests::{beside, received, run};
use crate::connections::tests::TestClient;
use crate::ids::new_id;

fn hold(test: &mut TestClient, kind: ItemKind, id: u128) -> Id {
    let mut item = Item::new(Id::for_test(id), kind);
    give_form(&mut item, None, &mut new_id);
    let id = item.id;
    let given = (test.client.inventory).give(item, StackLimits::NONE, &mut new_id);
    assert!(given.is_ok());
    test.client.inventory.wear(id).expect("held or worn");
    id
}

fn condition(test: &TestClient, id: Id) -> u16 {
    test.client
        .inventory
        .find(id)
        .expect("carried")
        .condition
        .now
}

#[test]
fn a_sword_wears_by_the_blows_it_lands_and_the_player_hears() {
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    let sword = hold(&mut test, ItemKind::Sword, 901);
    received(&mut test);
    for _ in 0..3 {
        test.send(&[ClientMessage::UseAbility {
            ability: Ability::Attack,
            target: Some(mob),
        }]);
        run(&mut test, 20, false);
    }
    assert!(condition(&test, sword) < FULL, "worn by the blows");
    let told = received(&mut test);
    assert!(
        told.iter()
            .any(|m| matches!(m, ServerMessage::Inventory(_)))
    );
}

#[test]
fn armour_wears_by_the_blows_it_takes() {
    let (mut test, _) = beside(CreatureKind::Kobold);
    let armour = hold(&mut test, ItemKind::TorsoArmour, 902);
    let on = test
        .client
        .inventory
        .worn
        .iter()
        .any(|item| item.id == armour);
    assert!(on, "the armour is worn");
    let mut worn = false;
    for _ in 0..60 {
        run(&mut test, 20, true);
        if condition(&test, armour) < FULL {
            worn = true;
            break;
        }
    }
    assert!(worn, "some of its blows land on the armour");
}
