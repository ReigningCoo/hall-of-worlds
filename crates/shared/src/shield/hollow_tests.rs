//! A shield's hollow (shields plan PR 4): darts only, so many, and thrown
//! from when none is in hand.

use super::*;
use crate::creature::{CreatureKind, Size};
use crate::id::Id;
use crate::item::{Holder, Inventory, Item, ItemKind, MoveRefused, Rotation, StackLimits};
use crate::item_form::ItemForm;
use crate::rng::Seed;

fn shield(design: Design, n: u128) -> Item {
    let mut rng = Seed::new(1).rng();
    let form = roll_design(&mut rng, design, Size::Medium, None).expect("rolls");
    let mut item = Item::new(Id::for_test(n), ItemKind::Shield);
    item.form = Some(ItemForm::Shield(Box::new(form)));
    item
}

/// A stack of `count` plumbatae, the first with id `n`.
fn darts(n: u128, count: u128) -> Item {
    let mut rng = Seed::new(2).rng();
    let design = crate::ranged::Design::Plumbata;
    let form = crate::ranged::roll_design(&mut rng, design, Size::Medium, None).expect("rolls");
    let one = |id: u128| {
        let mut item = Item::new(Id::for_test(id), ItemKind::ThrowingDart);
        item.form = Some(ItemForm::Ranged(form));
        item
    };
    let mut stack = one(n);
    for more in 1..count {
        stack.put_on(one(n + more));
    }
    stack
}

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory {
        creature: CreatureKind::Human,
        size: (40, 40),
        ..Inventory::default()
    };
    for item in items {
        (inventory.give(item, StackLimits::NONE, &mut crate::id::stand_ins())).expect("room");
    }
    inventory
}

#[test]
fn only_designs_with_a_hollow_have_a_grid() {
    let clipeus = shield(Design::Clipeus, 1);
    let hollow = clipeus.container().expect("a hollow");
    assert_eq!(hollow.most, Some(5));
    assert_eq!(hollow.only, HOLLOW_TAKES);
    assert!(shield(Design::Buckler, 2).container().is_none());
}

#[test]
fn the_hollow_takes_its_darts_and_no_more() {
    let mut inventory = carrying(vec![shield(Design::Clipeus, 1), darts(10, 7)]);
    inventory.wear(Id::for_test(1)).unwrap();
    let hollow = Holder::Inside(Id::for_test(1));
    let seven = Id::for_test(10);
    let refused = inventory.check_move(seven, hollow, 0, 0, Rotation::None);
    assert_eq!(refused, Err(MoveRefused::TooMany));
    let five = inventory
        .lift_count(seven, 5, &mut crate::id::stand_ins())
        .unwrap();
    inventory
        .move_item(five, hollow, 0, 0, Rotation::None)
        .expect("five fit");
    assert_eq!(inventory.grid(hollow).map(<[_]>::len), Some(1));
}

#[test]
fn ranged_attack_throws_from_the_hollow_with_no_dart_in_hand() {
    let mut inventory = carrying(vec![shield(Design::Clipeus, 1), darts(10, 3)]);
    inventory.wear(Id::for_test(1)).unwrap();
    assert!(inventory.held_launcher().is_none());
    let hollow = Holder::Inside(Id::for_test(1));
    inventory
        .move_item(Id::for_test(10), hollow, 0, 0, Rotation::None)
        .unwrap();
    let launcher = inventory.held_launcher().expect("a dart from the hollow");
    assert_eq!(launcher.item.kind, ItemKind::ThrowingDart);
    let one = inventory.take_one(launcher.item.id, &mut crate::id::stand_ins());
    assert!(one.is_some());
    assert_eq!(
        inventory.find(Id::for_test(1)).unwrap().contents[0]
            .item
            .count(),
        2
    );
}

#[test]
fn a_dart_from_a_stack_is_thrown_by_its_own_weight() {
    use crate::ranged::{HeldLauncher, draw_ms, loose};
    let (one, five) = (darts(10, 1), darts(10, 5));
    let alone = HeldLauncher::of(&one).unwrap();
    let stacked = HeldLauncher::of(&five).unwrap();
    assert_eq!(stacked.thrown_grams(), one.own_weight());
    assert_eq!(draw_ms(&stacked, 50), draw_ms(&alone, 50));
    let harm = |held| loose(held, None, 50).unwrap().shot.harm;
    assert_eq!(harm(&stacked), harm(&alone));
}
