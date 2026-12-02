//! Holding a shield (shields plan PR 1): it fills its hand, and is never a
//! weapon.

use super::*;
use crate::blade::Hands;
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{ItemForm, ItemOrder, make_item};
use crate::rng::Seed;
use crate::wear::WearRefused;

/// An item of this kind, rolled for a human, with id `n`.
fn item(kind: ItemKind, n: u128) -> Item {
    let order = ItemOrder::plain(kind, Quality::Common);
    let mut new_id = || Id::for_test(1000 + n);
    make_item(
        &order,
        CreatureKind::Human,
        Id::for_test(n),
        Seed::new(n as u64),
        None,
        &mut new_id,
    )
}

/// A sword with a hilt for `hands`.
fn sword(n: u128, hands: Hands) -> Item {
    let mut sword = item(ItemKind::Sword, n);
    if let Some(ItemForm::Blade(form)) = &mut sword.form {
        form.hands = hands;
    }
    sword
}

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory {
        creature: CreatureKind::Human,
        size: (40, 40),
        ..Inventory::default()
    };
    for item in items {
        inventory
            .give(item, StackLimits::NONE, &mut crate::id::stand_ins())
            .expect("room");
    }
    inventory
}

#[test]
fn a_shield_is_held_beside_one_weapon_and_is_not_a_weapon() {
    let shield = item(ItemKind::Shield, 1);
    assert!(matches!(shield.form, Some(ItemForm::Shield(_))));
    assert!(Weapon::of(&shield).is_none());
    let mut inventory = carrying(vec![shield, sword(2, Hands::One)]);
    inventory.wear(Id::for_test(1)).unwrap();
    inventory.wear(Id::for_test(2)).unwrap();
    let wielded = Wielded::of(&inventory);
    assert!(!wielded.is_dual());
    assert_eq!(
        wielded.main.family,
        Some(WeaponType::Blade(crate::blade::Family::Sword))
    );
    let held = wielded.shield.expect("the shield is held");
    assert_eq!(held.id, Id::for_test(1));
}

#[test]
fn a_shield_alone_leaves_bare_hands() {
    let mut inventory = carrying(vec![item(ItemKind::Shield, 1)]);
    inventory.wear(Id::for_test(1)).unwrap();
    let wielded = Wielded::of(&inventory);
    assert_eq!(wielded.main, Weapon::UNARMED);
    assert!(wielded.shield.is_some());
}

#[test]
fn a_shield_refuses_a_second_weapon_and_a_second_shield() {
    let items = vec![
        item(ItemKind::Shield, 1),
        sword(2, Hands::One),
        sword(3, Hands::One),
        item(ItemKind::Shield, 4),
    ];
    let mut inventory = carrying(items);
    inventory.wear(Id::for_test(1)).unwrap();
    assert_eq!(
        inventory.wear(Id::for_test(4)),
        Err(WearRefused::Clash(Id::for_test(1)))
    );
    inventory.wear(Id::for_test(2)).unwrap();
    assert!(matches!(
        inventory.wear(Id::for_test(3)),
        Err(WearRefused::Clash(_))
    ));
}

#[test]
fn a_shield_and_a_two_handed_weapon_refuse_each_other() {
    let mut inventory = carrying(vec![item(ItemKind::Shield, 1), sword(2, Hands::Two)]);
    inventory.wear(Id::for_test(1)).unwrap();
    assert_eq!(
        inventory.wear(Id::for_test(2)),
        Err(WearRefused::Clash(Id::for_test(1)))
    );
    let mut inventory = carrying(vec![item(ItemKind::Shield, 1), sword(2, Hands::Two)]);
    inventory.wear(Id::for_test(2)).unwrap();
    assert_eq!(
        inventory.wear(Id::for_test(1)),
        Err(WearRefused::Clash(Id::for_test(2)))
    );
}

#[test]
fn two_weapons_leave_no_hand_for_a_shield() {
    let items = vec![
        sword(1, Hands::One),
        sword(2, Hands::One),
        item(ItemKind::Shield, 3),
    ];
    let mut inventory = carrying(items);
    inventory.wear(Id::for_test(1)).unwrap();
    inventory.wear(Id::for_test(2)).unwrap();
    assert!(matches!(
        inventory.wear(Id::for_test(3)),
        Err(WearRefused::Clash(_))
    ));
}

#[test]
fn a_held_shield_gives_no_armour_bonuses() {
    let shield = item(ItemKind::Shield, 1);
    assert!(crate::bonus::item_bonuses(&shield).is_empty());
}

#[test]
fn a_shield_asks_strength_by_its_weight() {
    let shield = item(ItemKind::Shield, 1);
    let asked = crate::requirement::item_requirements(&shield);
    assert!(matches!(
        asked.as_slice(),
        [crate::requirement::Requirement::Attribute {
            attribute: crate::sheet::Attribute::Strength,
            ..
        }]
    ));
}
