use super::WorkBench;
use crate::companion::CompanionRefusal;
use crate::durability::{Condition, FULL, RepairPlace};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Placed, Rotation};
use crate::skill::Skills;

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

fn new_id() -> impl FnMut() -> Id {
    let mut next = 1_000;
    move || {
        next += 1;
        Id::for_test(next)
    }
}

fn bench<'a>(
    gear: &'a Inventory,
    chest: &'a [Item],
    theirs: Option<&'a Item>,
    skills: &'a Skills,
) -> WorkBench<'a> {
    WorkBench {
        gear,
        chest,
        theirs,
        place: RepairPlace::default(),
        skills,
    }
}

#[test]
fn their_whetstone_sharpens_the_owners_sword_and_hands_it_back() {
    let gear = carrying(vec![worn(ItemKind::Whetstone, 2, FULL)]);
    let sword = worn(ItemKind::Sword, 1, 4_000);
    let skills = Skills::default();
    let work = bench(&gear, &[], Some(&sword), &skills);
    let plan = work.plan(None).unwrap();
    assert_eq!(plan.item, Id::for_test(1));
    let done = work.repair(&plan, None, &mut new_id()).unwrap();
    let back = done.theirs.unwrap();
    assert!(back.condition.now > 4_000);
    assert!(done.gear.find(Id::for_test(1)).is_none(), "never kept");
    assert!(
        done.gear.find(Id::for_test(2)).is_some(),
        "its own tool stays"
    );
}

#[test]
fn without_a_tool_it_lacks_things_and_with_nothing_worn_there_is_nothing() {
    let skills = Skills::default();
    let sword = worn(ItemKind::Sword, 1, 4_000);
    let empty = carrying(Vec::new());
    let work = bench(&empty, &[], Some(&sword), &skills);
    assert_eq!(work.plan(None), Err(CompanionRefusal::LacksThings));
    let whole = carrying(vec![worn(ItemKind::Sword, 3, FULL)]);
    let work = bench(&whole, &[], None, &skills);
    assert_eq!(work.plan(None), Err(CompanionRefusal::NothingToRepair));
}

#[test]
fn its_own_worst_with_the_chests_tool() {
    let gear = carrying(vec![worn(ItemKind::Sword, 1, 4_000)]);
    let chest = vec![worn(ItemKind::Whetstone, 2, FULL)];
    let skills = Skills::default();
    let work = bench(&gear, &chest, None, &skills);
    let plan = work.plan(None).unwrap();
    let done = work.repair(&plan, None, &mut new_id()).unwrap();
    assert!(done.gear.find(Id::for_test(1)).unwrap().condition.now > 4_000);
    assert_eq!(done.chest[0].0, Id::for_test(2));
    assert!(done.theirs.is_none());
}
