use super::super::{ARROW_VOLLEY, Device, Setter, TrapAt, TrapPiece};
use super::*;
use crate::item::{ItemKind, Quality, StackLimits};
use crate::item_form::ItemForm;
use crate::ranged::{AmmoMake, Head, roll_ammo};
use crate::rng::Seed;

/// `count` arrows with this head, broken or whole, as stack `n`.
fn arrows(n: u128, count: u32, (head, damaged): (Head, bool)) -> Item {
    let make = AmmoMake {
        ammo: Ammo::Arrow,
        head: Some(head),
        damaged,
    };
    let form = roll_ammo(&mut Seed::new(3).rng(), ItemKind::Arrow, Some(make), None);
    let mut item = Item::new(Id::for_test(n), ItemKind::Arrow);
    item.form = Some(ItemForm::Ammo(form.expect("made")));
    item.count = count;
    item
}

fn carrying(stacks: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    for stack in stacks {
        inventory
            .give(stack, StackLimits::NONE, &mut crate::id::stand_ins())
            .expect("room");
    }
    inventory
}

fn carried(inventory: &Inventory) -> u32 {
    (inventory.items.iter())
        .map(|placed| placed.item.count())
        .sum()
}

fn trap() -> SetTrap {
    let at = TrapAt::Wall {
        x: 4,
        y: 4,
        wall: (5, 4),
    };
    let piece = TrapPiece::Device(Device::ArrowTrap);
    let me = Setter::Character(Id::for_test(1));
    SetTrap::new(Id::for_test(7), piece, at, Quality::Common, me)
}

#[test]
fn twelve_are_taken_and_the_rest_kept() {
    let mut inventory = carrying(vec![arrows(1, 24, (Head::Bodkin, false))]);
    assert!(inventory.has_arrows_to_load());
    let taken = inventory.take_arrows_to_load(&mut crate::id::stand_ins());
    let count: u32 = taken.iter().map(Item::count).sum();
    assert_eq!(count, u32::from(MOST_LOADED));
    assert_eq!(carried(&inventory), 12);
}

#[test]
fn whole_ones_go_in_before_broken_and_fewer_than_twelve_will_do() {
    let mut inventory = carrying(vec![
        arrows(1, 2, (Head::Bodkin, true)),
        arrows(2, 5, (Head::Bodkin, false)),
    ]);
    let taken = inventory.take_arrows_to_load(&mut crate::id::stand_ins());
    let counts: Vec<u32> = taken.iter().map(Item::count).collect();
    assert_eq!(counts, [5, 2]);
    assert_eq!(carried(&inventory), 0);
    assert!(!inventory.has_arrows_to_load());
    let none = inventory.take_arrows_to_load(&mut crate::id::stand_ins());
    assert!(none.is_empty());
}

#[test]
fn a_volley_shoots_the_arrows_put_in_and_leaves_the_others() {
    let mut trap = trap();
    trap.load(vec![
        arrows(1, 2, (Head::Fire, false)),
        arrows(2, 3, (Head::Bodkin, false)),
    ]);
    assert_eq!(trap.arrows, 5);
    let from = |number| trap.loaded_arrow(number).map(|stack| stack.id);
    let (first, second) = (Some(Id::for_test(1)), Some(Id::for_test(2)));
    assert_eq!([from(0), from(1), from(2)], [first, first, second]);
    assert_eq!([from(4), from(5)], [second, None]);

    trap.went_off(0);
    assert_eq!((trap.arrows, trap.spent), (5 - ARROW_VOLLEY, false));
    let left: Vec<(Id, u32)> = (trap.loaded.iter())
        .map(|stack| (stack.id, stack.count()))
        .collect();
    assert_eq!(left, [(Id::for_test(2), 2)]);

    trap.went_off(0);
    assert!(trap.spent && trap.arrows == 0 && trap.loaded.is_empty());
}
