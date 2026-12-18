use super::mending::{mend, next_mending};
use crate::durability::{Condition, FULL};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Placed, Quality, Rotation};
use crate::material::Material;
use crate::skill::Skills;
use crate::stock::{Stock, StockForm, new_item};

fn worn(kind: ItemKind, id: u128, now: u16) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    item.condition = Condition::new(now, FULL);
    item
}

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory {
        size: (12, 12),
        ..Inventory::default()
    };
    for (x, item) in items.into_iter().enumerate() {
        inventory.items.push(Placed {
            item,
            x: (x * 2) as u8,
            y: 0,
            rotation: Rotation::default(),
        });
    }
    inventory
}

fn thread(id: u128, grams: u32) -> Item {
    let form = StockForm {
        stock: Stock::Thread,
        material: Material::Linen,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

fn new_id() -> impl FnMut() -> Id {
    let mut next = 1_000;
    move || {
        next += 1;
        Id::for_test(next)
    }
}

#[test]
fn a_whetstone_in_the_chest_sharpens_their_sword_and_goes_back_worn() {
    let gear = carrying(vec![worn(ItemKind::Sword, 1, 4_000)]);
    let chest = vec![worn(ItemKind::Whetstone, 2, FULL)];
    let done = mend(&gear, &chest, &Skills::default(), &mut new_id()).unwrap();
    assert_eq!(done.plan.item, Id::for_test(1));
    let sword = done.gear.find(Id::for_test(1)).unwrap();
    assert!(sword.condition.now > 4_000);
    assert!(done.gear.find(Id::for_test(2)).is_none(), "never kept");
    let (id, back) = &done.chest[0];
    assert_eq!(*id, Id::for_test(2));
    assert!(back.as_ref().unwrap().condition.now < FULL, "worn as usual");
}

#[test]
fn their_own_tools_work_too_and_the_chest_is_left_alone() {
    let gear = carrying(vec![
        worn(ItemKind::Sword, 1, 4_000),
        worn(ItemKind::Whetstone, 2, FULL),
    ]);
    let chest = vec![worn(ItemKind::Axe, 3, 1_000)];
    let done = mend(&gear, &chest, &Skills::default(), &mut new_id()).unwrap();
    assert_eq!(done.plan.item, Id::for_test(1), "never the chest's own");
    assert!(done.chest.is_empty(), "an axe mends nothing");
}

#[test]
fn nothing_to_do_without_a_tool_or_with_nothing_worn() {
    let gear = carrying(vec![worn(ItemKind::Sword, 1, 4_000)]);
    assert!(next_mending(&gear, &[], &Skills::default()).is_none());
    let whole = carrying(vec![worn(ItemKind::Sword, 1, FULL)]);
    let chest = vec![worn(ItemKind::Whetstone, 2, FULL)];
    assert!(next_mending(&whole, &chest, &Skills::default()).is_none());
}

#[test]
fn thread_from_the_chest_is_used_with_a_borrowed_awl() {
    let gear = carrying(vec![worn(ItemKind::Boots, 1, 2_000)]);
    let chest = vec![worn(ItemKind::Awl, 2, FULL), thread(3, 1_000)];
    let done = mend(&gear, &chest, &Skills::default(), &mut new_id()).unwrap();
    let (_, thread_back) = (done.chest.iter())
        .find(|(id, _)| *id == Id::for_test(3))
        .unwrap();
    let grams = thread_back
        .as_ref()
        .and_then(|item| item.stock())
        .unwrap()
        .grams;
    assert!(grams < 1_000, "some used");
    assert!(done.gear.find(Id::for_test(1)).unwrap().condition.now > 2_000);
}

#[test]
fn the_worst_is_mended_first() {
    let gear = carrying(vec![
        worn(ItemKind::Sword, 1, 6_000),
        worn(ItemKind::Dagger, 2, 1_000),
    ]);
    let chest = vec![worn(ItemKind::Whetstone, 3, FULL)];
    let plan = next_mending(&gear, &chest, &Skills::default()).unwrap();
    assert_eq!(plan.item, Id::for_test(2));
}
