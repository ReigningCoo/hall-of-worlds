use super::*;
use crate::crafting_bench::{BenchTools, Craft};
use crate::durability::{Condition, FULL};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Placed, Quality, Rotation};
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};

fn worn(kind: ItemKind, id: u128, now: u16, ceiling: u16) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    item.condition = Condition::new(now, ceiling);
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
            x: (x * 2) as u8 % 12,
            y: (x * 2 / 12 * 3) as u8,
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

#[test]
fn each_item_is_mended_its_own_way() {
    let item = |kind| Item::new(Id::for_test(1), kind);
    assert_eq!(method(&item(ItemKind::Sword)), Some(Method::Sharpen));
    assert_eq!(method(&item(ItemKind::Boots)), Some(Method::Stitch));
    assert_eq!(method(&item(ItemKind::Cauldron)), Some(Method::Clean));
    assert_eq!(method(&item(ItemKind::Whetstone)), Some(Method::Clean));
    assert_eq!(
        method(&item(ItemKind::Fruit)),
        None,
        "food decays, never wears"
    );
}

#[test]
fn how_much_comes_back_goes_by_the_sub_skill_up_to_the_ceiling() {
    let sword = worn(ItemKind::Sword, 1, 4_000, 9_000);
    let mut skills = Skills::default();
    // Half of what is missing at no skill.
    assert_eq!(repaired_to(&sword, Method::Sharpen, &skills), 6_500);
    let precision = SkillId::find(crate::smithing::PRECISION).unwrap();
    skills.set_percent(precision, 100);
    assert_eq!(
        repaired_to(&sword, Method::Sharpen, &skills),
        9_000,
        "never past the ceiling"
    );
    // Cleaning goes back to the ceiling whatever the skill.
    let cauldron = worn(ItemKind::Cauldron, 2, 100, 8_000);
    assert_eq!(
        repaired_to(&cauldron, Method::Clean, &Skills::default()),
        8_000
    );
}

#[test]
fn a_whetstone_sharpens_and_wears_but_never_lowers_the_ceiling() {
    let sword = worn(ItemKind::Sword, 1, 5_000, 9_000);
    let stone = Item::new(Id::for_test(2), ItemKind::Whetstone);
    let mut carried = carrying(vec![sword.clone()]);
    let skills = Skills::default();
    assert_eq!(
        plan_repair(&carried, None, sword.id, &skills),
        Err(RepairRefused::NoTool)
    );
    carried = carrying(vec![sword.clone(), stone.clone()]);
    let plan = plan_repair(&carried, None, sword.id, &skills).unwrap();
    assert_eq!(plan.tools, vec![RepairTool::Carried(stone.id)]);
    assert!(plan.seconds > REPAIR_SECONDS);
    let done = apply_repair(&plan, &mut carried, None, &mut || Id::for_test(99)).unwrap();
    assert!(done.carried && !done.bench);
    let mended = carried.find(sword.id).unwrap().condition;
    assert_eq!(mended, Condition::new(7_000, 9_000));
    assert!(
        carried.find(stone.id).unwrap().condition.now < FULL,
        "the stone wears"
    );
}

#[test]
fn a_forge_grindstone_is_used_before_a_carried_whetstone() {
    let sword = worn(ItemKind::Sword, 1, 5_000, FULL);
    let mut forge = BenchTools::new(Craft::Forge);
    forge
        .put(Item::new(Id::for_test(3), ItemKind::Grindstone))
        .unwrap();
    let carried = carrying(vec![sword.clone()]);
    let plan = plan_repair(&carried, Some(&forge), sword.id, &Skills::default()).unwrap();
    assert_eq!(plan.tools, vec![RepairTool::Bench(ItemKind::Grindstone)]);
}

#[test]
fn stitching_uses_thread_by_what_comes_back() {
    let boots = worn(ItemKind::Boots, 1, 0, FULL);
    let awl = Item::new(Id::for_test(2), ItemKind::Awl);
    let skills = Skills::default();
    let carried = carrying(vec![boots.clone(), awl.clone()]);
    assert_eq!(
        plan_repair(&carried, None, boots.id, &skills),
        Err(RepairRefused::NoMaterial)
    );
    let mut carried = carrying(vec![boots.clone(), awl, thread(3, 500)]);
    let plan = plan_repair(&carried, None, boots.id, &skills).unwrap();
    let (piece, grams) = plan.material.unwrap();
    assert_eq!(piece, Id::for_test(3));
    assert_eq!(grams, material_grams(&boots, Method::Stitch, 5_000));
    apply_repair(&plan, &mut carried, None, &mut || Id::for_test(99)).unwrap();
    let left = carried.find(piece).and_then(Item::stock).unwrap().grams;
    assert_eq!(left, 500 - grams);
}

#[test]
fn bench_tools_are_cleaned_for_nothing() {
    let mut forge = BenchTools::new(Craft::Forge);
    forge.put(worn(ItemKind::Anvil, 3, 2_000, FULL)).unwrap();
    let mut carried = Inventory::default();
    let plan = plan_repair(&carried, Some(&forge), Id::for_test(3), &Skills::default()).unwrap();
    assert_eq!(
        (plan.method, plan.at, plan.seconds),
        (Method::Clean, RepairAt::Bench, CLEAN_SECONDS)
    );
    assert!(plan.tools.is_empty() && plan.material.is_none());
    let done = apply_repair(&plan, &mut carried, Some(&mut forge), &mut || {
        Id::for_test(9)
    })
    .unwrap();
    assert!(done.bench);
    assert!(forge.tools()[0].condition.is_perfect());
}

#[test]
fn nothing_past_its_ceiling_is_repaired() {
    let sword = worn(ItemKind::Sword, 1, 6_000, 6_000);
    let carried = carrying(vec![
        sword.clone(),
        Item::new(Id::for_test(2), ItemKind::Whetstone),
    ]);
    let refused = plan_repair(&carried, None, sword.id, &Skills::default());
    assert_eq!(
        refused,
        Err(RepairRefused::NothingToRepair),
        "decay is never undone"
    );
}

#[test]
fn the_worst_working_item_is_chosen_and_teaches_repair() {
    let sword = worn(ItemKind::Sword, 1, 8_000, FULL);
    let knife = worn(ItemKind::Knife, 2, 3_000, FULL);
    let stone = Item::new(Id::for_test(3), ItemKind::Whetstone);
    let carried = carrying(vec![sword, knife.clone(), stone]);
    assert_eq!(
        choose_repair(&carried, None, &Skills::default()),
        Some(knife.id)
    );
    assert!(can_repair_carried(&carried));
    let mut learned = crate::ability::Learned::default();
    learned.learn_from(&carried);
    assert!(learned.knows(crate::ability::Ability::Repair));
    let untaught = carrying(vec![worn(ItemKind::Sword, 1, 8_000, FULL)]);
    assert!(!can_repair_carried(&untaught), "no fitting tool carried");
}

#[test]
fn the_progress_bar_has_flavour() {
    let cauldron = Item::new(Id::for_test(1), ItemKind::Cauldron);
    assert_eq!(
        repair_words(&cauldron, Method::Clean),
        "Scouring the cauldron…"
    );
    let sword = Item::new(Id::for_test(2), ItemKind::Sword);
    assert!(repair_words(&sword, Method::Sharpen).starts_with("Sharpening the "));
}
