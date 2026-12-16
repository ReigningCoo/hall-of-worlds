//! Butchered parts stacking (owner, 2026-12-15): by the kind of animal and
//! piece, each keeping its own weight, coat and clock, the oldest on top,
//! a rotten one splitting off.

use super::{ButcheredForm, Piece};
use crate::durability::{Condition, FULL};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::ItemForm;

fn heart(animal: &str, grams: u32, id: u128, now: u16) -> Item {
    let mut item = Item::new(Id::for_test(id), ItemKind::AnimalPart);
    item.quality = Some(Quality::Common);
    item.condition = Condition::new(now, FULL);
    item.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: animal.to_owned(),
        piece: Piece::Organ("heart".into()),
        name: "Heart".to_owned(),
        grams,
        coat: Some([id as u8, 0, 0]),
    }));
    item
}

#[test]
fn hearts_of_one_kind_of_animal_stack_and_others_dont() {
    let goat = heart("goat", 200, 1, FULL);
    assert!(
        goat.looks_like(&heart("goat", 250, 2, 6_000)),
        "weight, coat, age"
    );
    assert!(!goat.looks_like(&heart("pig", 200, 3, FULL)));
    let bigger = heart("goat", 1_000, 4, FULL);
    assert_ne!(goat.shape(), bigger.shape());
    assert!(!goat.looks_like(&bigger), "never in different cells");
}

#[test]
fn the_oldest_comes_off_first_and_the_stack_keeps_its_id() {
    let mut stack = heart("goat", 200, 1, 3_000);
    stack.put_on(heart("goat", 220, 2, 9_000));
    stack.put_on(heart("goat", 240, 3, 6_000));
    assert_eq!(stack.id, Id::for_test(1), "still the same stack");
    let order: Vec<u16> = stack.members().map(|one| one.condition.now).collect();
    assert_eq!(order, [9_000, 6_000, 3_000], "freshest at the bottom");
    assert_eq!(stack.total_weight(), 660, "each keeps its weight");
    let top = stack.take_top(&mut || Id::NOBODY).unwrap();
    assert_eq!(top.condition.now, 3_000);
    let ids: Vec<Id> = stack.members().map(|one| one.id).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(ids.len(), sorted.len(), "no id twice");
}

#[test]
fn one_rotting_splits_off_and_the_rest_stay_whole() {
    let mut carried = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for one in [heart("goat", 200, 1, FULL), heart("goat", 200, 2, 1)] {
        (carried.give(one, StackLimits::default(), stand_ins)).unwrap();
    }
    assert_eq!(carried.items.len(), 1, "one stack");
    let decayed = carried.decay(3_600, 0);
    assert!(
        decayed.spoiled && decayed.rotted.is_empty(),
        "put beside it"
    );
    let kinds: Vec<(ItemKind, u32)> = (carried.items.iter())
        .map(|placed| (placed.item.kind, placed.item.count()))
        .collect();
    assert_eq!(kinds, [(ItemKind::AnimalPart, 1), (ItemKind::Spoiled, 1)]);
    let kept = &carried.items[0].item;
    assert_eq!(kept.id, Id::for_test(1));
    assert!(!kept.condition.is_broken());
}

#[test]
fn the_bottom_rotting_leaves_the_stack_its_id() {
    let mut stack = heart("goat", 200, 1, 1);
    stack.above.push(heart("goat", 200, 2, FULL));
    let decayed = stack.decay(3_600, 0, 20);
    assert_eq!(decayed.rotted.len(), 1);
    assert_eq!(
        (stack.id, stack.kind),
        (Id::for_test(1), ItemKind::AnimalPart)
    );
    let off = &decayed.rotted[0].item;
    assert_eq!((off.id, off.kind), (Id::for_test(2), ItemKind::Spoiled));
}

#[test]
fn weight_limits_hold() {
    let limits = StackLimits::default();
    let mut stack = heart("goat", 300, 1, FULL);
    for id in 2..=6 {
        stack.put_on(heart("goat", 300, id, FULL));
    }
    assert_eq!(
        limits.room(&stack, &heart("goat", 300, 7, FULL)),
        0,
        "2 kg a cell"
    );
    stack.take_top(&mut || Id::NOBODY);
    assert_eq!(limits.room(&stack, &heart("goat", 300, 7, FULL)), 1);
}
