use shared::craft::MaterialUse;
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, StackLimits};
use shared::material::Material;
use shared::stock::{Stock, StockForm, new_item};

use super::*;

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    for item in items {
        (inventory.give(item, StackLimits::default(), &mut stand_ins())).unwrap();
    }
    inventory
}

fn ingot(grams: u32) -> Item {
    let form = StockForm {
        stock: Stock::Ingot,
        material: Material::Iron,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, shared::item::Quality::Common, Id::for_test(1), None)
}

/// What is left of the ingot.
fn left(carried: &Inventory) -> Option<Item> {
    carried.carried_piece(Id::for_test(1)).cloned()
}

#[test]
fn each_run_is_counted_by_what_it_takes_itself() {
    let carried = carrying(vec![ingot(1000)]);
    // The first takes 200 g, the rest 400 g each: 1 + 2, not 5.
    let check = |carried: &Inventory| {
        let piece = left(carried)?;
        (piece.stock()?.grams >= 400).then_some((piece, 400))
    };
    let take = |carried: &mut Inventory, (piece, grams): &(Item, u32)| {
        take_grams(carried, piece, no_waste(*grams));
    };
    let first = (left(&carried).unwrap(), 200);
    assert_eq!(runs_in_a_row(carried.clone(), &first, 99, check, take), 3);
    assert_eq!(runs_in_a_row(carried, &first, 2, check, take), 2);
}

#[test]
fn a_piece_keeps_its_id_as_grams_go_and_goes_with_the_last() {
    let mut carried = carrying(vec![ingot(1000)]);
    let used = MaterialUse {
        grams: 400,
        waste_percent: 25,
    };
    let piece = left(&carried).unwrap();
    take_grams(&mut carried, &piece, used);
    let piece = left(&carried).unwrap();
    assert_eq!(piece.stock().unwrap().grams, 1000 - used.taken());
    take_grams(&mut carried, &piece, used);
    assert!(left(&carried).is_none());
}

#[test]
fn counted_kinds_go_from_any_stack() {
    let mut sand = Item::new(Id::for_test(2), ItemKind::Sand);
    sand.count = 5;
    let mut carried = carrying(vec![sand]);
    take_kind(&mut carried, ItemKind::Sand, 3);
    assert_eq!(carried.count_of(ItemKind::Sand), 2);
    take_kind(&mut carried, ItemKind::Sand, 3);
    assert_eq!(carried.count_of(ItemKind::Sand), 0);
}
