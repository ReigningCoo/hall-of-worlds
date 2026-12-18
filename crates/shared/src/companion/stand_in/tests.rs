//! Stand-ins: alike but for quality and grams, the best taken first, each
//! once while another will do, and the hireling's own kept.

use super::*;
use crate::id::stand_ins;
use crate::item::{ItemKind, Quality, StackLimits};
use crate::material::Material;
use crate::smithing::{SmithWork, SmithingOrder};
use crate::stock::{Stock, StockForm, new_item};

fn ingot(metal: Material, grams: u32, quality: Quality, id: u128) -> Item {
    let form = StockForm {
        stock: Stock::Ingot,
        material: metal,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, quality, Id::for_test(id), None)
}

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    for item in items {
        let given = inventory.give(item, StackLimits::NONE, &mut stand_ins());
        assert!(given.is_ok());
    }
    inventory
}

fn weld(a: u128, b: u128) -> SmithingOrder {
    SmithingOrder {
        steps: Vec::new(),
        work: SmithWork::Weld {
            a: Id::for_test(a),
            b: Id::for_test(b),
            folds: 1,
        },
        bench: None,
        count: 1,
    }
}

#[test]
fn alike_but_for_quality_and_grams() {
    let iron = ingot(Material::Iron, 1000, Quality::Common, 1);
    let other = ingot(Material::Iron, 400, Quality::Rare, 2);
    let steel = ingot(Material::Steel, 1000, Quality::Common, 3);
    assert!(stands_in(&iron, &other));
    assert!(!stands_in(&iron, &steel));
    let coin = Item::new(Id::for_test(4), ItemKind::CopperCoin);
    assert!(!stands_in(&iron, &coin));
}

#[test]
fn best_first_and_each_once() {
    let patterns = vec![
        ingot(Material::Iron, 1000, Quality::Common, 1),
        ingot(Material::Iron, 1000, Quality::Common, 2),
    ];
    let own = carrying(vec![
        ingot(Material::Iron, 900, Quality::Common, 10),
        ingot(Material::Iron, 900, Quality::Rare, 11),
    ]);
    let order = with_stand_ins(&weld(1, 2), &patterns, &own, |_| false).expect("stood in");
    let SmithWork::Weld { a, b, .. } = order.work else {
        panic!("still a weld");
    };
    assert_eq!((a, b), (Id::for_test(11), Id::for_test(10)));
}

#[test]
fn own_and_lying_kept_and_none_without_a_stand_in() {
    let own = carrying(vec![ingot(Material::Iron, 900, Quality::Common, 10)]);
    let order = with_stand_ins(&weld(10, 20), &[], &own, |id| id == Id::for_test(20));
    assert_eq!(order, Some(weld(10, 20)));
    let patterns = vec![ingot(Material::Steel, 1000, Quality::Common, 1)];
    assert_eq!(
        with_stand_ins(&weld(10, 1), &patterns, &own, |_| false),
        None
    );
}
