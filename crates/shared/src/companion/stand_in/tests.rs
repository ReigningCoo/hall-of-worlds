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

/// A blank for a longsword or a cup's Greenware, by who made it and how.
fn work_piece(becomes: ItemKind, material: Material, id: u128, grams: u32) -> Item {
    let form = crate::craft::WorkForm {
        becomes,
        material,
        grams,
        materials: Quality::Rare,
        history: crate::craft::WorkHistory {
            roots: vec![(ItemKind::Blowpipe, grams.into())],
            ..Default::default()
        },
        stage: 1,
        construction: None,
        pattern: None,
        jewel: None,
        rolls: Some(Id::for_test(id)),
        pot: None,
    };
    crate::craft::new_work_piece(form, Quality::Common, Id::for_test(id), None)
}

#[test]
fn a_blank_stands_in_for_another_of_the_same_kind() {
    for (kind, material) in [
        (ItemKind::Longsword, Material::Iron),
        (ItemKind::Vessel, Material::Earthenware),
    ] {
        let owners = work_piece(kind, material, 1, 900);
        assert!(stands_in(&owners, &work_piece(kind, material, 2, 850)));
        let other = work_piece(kind, Material::Steel, 3, 900);
        assert!(!stands_in(&owners, &other));
        let mut further = work_piece(kind, material, 4, 900);
        if let Some(ItemForm::Work(work)) = &mut further.form {
            work.stage = 2;
        }
        assert!(!stands_in(&owners, &further), "worked further");
    }
    let sword = work_piece(ItemKind::Longsword, Material::Iron, 1, 900);
    let dagger = work_piece(ItemKind::Dagger, Material::Iron, 2, 900);
    assert!(!stands_in(&sword, &dagger));
}
