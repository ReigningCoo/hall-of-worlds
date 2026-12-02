//! Bash through a connected client (shields plan PR 7): a blow with the
//! shield held, refused without one.

use shared::ability::Ability;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{ItemKind, Quality, StackLimits};
use shared::item_form::{ItemOrder, make_item};
use shared::protocol::ClientMessage;
use shared::rng::Seed;

use super::tests::{beside, mob_health, run};
use crate::connections::tests::TestClient;

fn bash(target: Id) -> ClientMessage {
    ClientMessage::UseAbility {
        ability: Ability::Bash,
        target: Some(target),
    }
}

/// Gives the player a shield, held, and what holding it teaches.
fn hold_a_shield(test: &mut TestClient) {
    let order = ItemOrder::plain(ItemKind::Shield, Quality::Common);
    let mut new_id = || Id::for_test(1007);
    let kind = CreatureKind::Human;
    let shield = make_item(
        &order,
        kind,
        Id::for_test(7),
        Seed::new(1),
        None,
        &mut new_id,
    );
    let inventory = &mut test.client.inventory;
    let stand_ins = &mut shared::id::stand_ins();
    inventory
        .give(shield, StackLimits::NONE, stand_ins)
        .unwrap();
    inventory.wear(Id::for_test(7)).unwrap();
    let learned = &mut test.client.sheet.abilities;
    assert!(learned.learn_from(&test.client.inventory));
}

#[test]
fn a_bash_with_a_shield_held_harms_the_target() {
    let (mut test, id) = beside(CreatureKind::Kobold);
    hold_a_shield(&mut test);
    let health = mob_health(&test, id).unwrap();
    test.send(&[bash(id)]);
    assert!(test.client.fight.pending.is_some(), "a bash wound up");
    run(&mut test, 60, false);
    assert!(mob_health(&test, id).unwrap() < health);
}

#[test]
fn no_bash_without_a_shield() {
    let (mut test, id) = beside(CreatureKind::Kobold);
    test.client.sheet.abilities.learn(Ability::Bash);
    test.send(&[bash(id)]);
    assert!(test.client.fight.pending.is_none());
}

#[test]
fn bashing_is_refused_in_the_inn() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevToInn]);
    assert!(crate::sites::refuses_harm(&test.client, Ability::Bash));
}
