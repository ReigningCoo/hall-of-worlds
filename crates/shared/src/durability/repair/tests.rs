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
        plan_repair(&carried, &RepairPlace::default(), sword.id, &skills),
        Err(RepairRefused::NoTool)
    );
    carried = carrying(vec![sword.clone(), stone.clone()]);
    let plan = plan_repair(&carried, &RepairPlace::default(), sword.id, &skills).unwrap();
    assert_eq!(plan.tools, vec![RepairTool::Carried(stone.id)]);
    assert!(plan.seconds > REPAIR_SECONDS);
    let done = apply_repair(&plan, &mut carried, None, None, &mut || Id::for_test(99)).unwrap();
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
    let plan = plan_repair(
        &carried,
        &RepairPlace::at(Some(&forge)),
        sword.id,
        &Skills::default(),
    )
    .unwrap();
    assert_eq!(plan.tools, vec![RepairTool::Bench(ItemKind::Grindstone)]);
}

#[test]
fn stitching_uses_thread_by_what_comes_back() {
    let boots = worn(ItemKind::Boots, 1, 0, FULL);
    let awl = Item::new(Id::for_test(2), ItemKind::Awl);
    let skills = Skills::default();
    let carried = carrying(vec![boots.clone(), awl.clone()]);
    assert_eq!(
        plan_repair(&carried, &RepairPlace::default(), boots.id, &skills),
        Err(RepairRefused::NoMaterial)
    );
    let mut carried = carrying(vec![boots.clone(), awl, thread(3, 500)]);
    let plan = plan_repair(&carried, &RepairPlace::default(), boots.id, &skills).unwrap();
    let (piece, grams) = plan.material.unwrap();
    assert_eq!(piece, Id::for_test(3));
    assert_eq!(grams, material_grams(&boots, Method::Stitch, 5_000));
    apply_repair(&plan, &mut carried, None, None, &mut || Id::for_test(99)).unwrap();
    let left = carried.find(piece).and_then(Item::stock).unwrap().grams;
    assert_eq!(left, 500 - grams);
}

#[test]
fn bench_tools_are_cleaned_for_nothing() {
    let mut forge = BenchTools::new(Craft::Forge);
    forge.put(worn(ItemKind::Anvil, 3, 2_000, FULL)).unwrap();
    let mut carried = Inventory::default();
    let plan = plan_repair(
        &carried,
        &RepairPlace::at(Some(&forge)),
        Id::for_test(3),
        &Skills::default(),
    )
    .unwrap();
    assert_eq!(
        (plan.method, plan.at, plan.seconds),
        (Method::Clean, RepairAt::Bench, CLEAN_SECONDS)
    );
    assert!(plan.tools.is_empty() && plan.material.is_none());
    let done = apply_repair(&plan, &mut carried, Some(&mut forge), None, &mut || {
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
    let refused = plan_repair(
        &carried,
        &RepairPlace::default(),
        sword.id,
        &Skills::default(),
    );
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
        choose_repair(&carried, &RepairPlace::default(), &Skills::default()),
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

#[test]
fn a_towns_forge_lends_its_grindstone_and_anvil_without_wearing() {
    let sword = worn(ItemKind::Sword, 1, 5_000, FULL);
    let carried = carrying(vec![sword.clone()]);
    let town = RepairPlace {
        town_forge: true,
        ..RepairPlace::default()
    };
    let plan = plan_repair(&carried, &town, sword.id, &Skills::default()).unwrap();
    assert_eq!(plan.tools, vec![RepairTool::Town(ItemKind::Grindstone)]);
    let needs = Method::Peen.needs(&carried, &town);
    assert_eq!(
        needs[0],
        Need {
            tool: ToolNeed::Hammer,
            found: None
        }
    );
    assert_eq!(needs[1].found, Some(RepairTool::Town(ItemKind::Anvil)));
}

#[test]
fn an_item_lying_in_reach_is_repaired_where_it_lies() {
    let sword = worn(ItemKind::Sword, 1, 5_000, FULL);
    let stone = Item::new(Id::for_test(2), ItemKind::Whetstone);
    let mut carried = carrying(vec![stone]);
    let mut lying = vec![sword.clone()];
    let place = RepairPlace {
        lying: &lying,
        ..RepairPlace::default()
    };
    let plan = plan_repair(&carried, &place, sword.id, &Skills::default()).unwrap();
    assert_eq!(plan.at, RepairAt::Lying);
    assert_eq!(
        choose_repair(&carried, &place, &Skills::default()),
        Some(sword.id)
    );
    let listed = repairable(&carried, &place);
    assert_eq!(listed.len(), 1);
    assert!(!listed[0].worn);
    let done = apply_repair(&plan, &mut carried, None, lying.first_mut(), &mut || {
        Id::for_test(9)
    })
    .unwrap();
    assert!(done.lying && !done.bench);
    assert!(lying[0].condition.now > 5_000);
}

#[test]
fn the_panel_lists_only_what_has_something_to_mend() {
    let mut carried = carrying(vec![
        worn(ItemKind::Sword, 1, 5_000, FULL),
        worn(ItemKind::Knife, 2, 6_000, 6_000),
        Item::new(Id::for_test(3), ItemKind::Fruit),
    ]);
    carried.worn.push(worn(ItemKind::Boots, 4, 100, FULL));
    let listed = repairable(&carried, &RepairPlace::default());
    let ids: Vec<(Id, bool)> = listed.iter().map(|one| (one.item.id, one.worn)).collect();
    assert!(ids.contains(&(Id::for_test(1), false)));
    assert!(ids.contains(&(Id::for_test(4), true)), "boots worn");
    assert_eq!(
        ids.len(),
        2,
        "the knife is at its ceiling, fruit doesn't wear"
    );
    assert_eq!(repair_seconds(Method::Clean, 5_000), CLEAN_SECONDS);
}

#[test]
fn one_on_a_stack_is_cleaned_and_worn() {
    let awl = |id, now| worn(ItemKind::Awl, id, now, FULL);
    let mut stack = awl(1, 9_000);
    stack.above = vec![awl(2, 9_000), awl(3, 9_000)];
    let mut carried = carrying(vec![stack]);
    let is_awl = |item: &Item| item.kind == ItemKind::Awl;
    let now = |carried: &Inventory, id| carried.find_within(Id::for_test(id)).unwrap().condition;
    // The top wears with use.
    assert!(carried.wear_carried_tool(is_awl));
    assert!(now(&carried, 3).now < 9_000);
    assert_eq!(now(&carried, 2).now, 9_000);
    // Each is cleaned by itself, whichever it is.
    let place = RepairPlace::default();
    for id in 1..=3 {
        let plan = plan_repair(&carried, &place, Id::for_test(id), &Skills::default()).unwrap();
        let new_id = &mut crate::id::stand_ins();
        let done = apply_repair(&plan, &mut carried, None, None, new_id).unwrap();
        assert!(done.carried);
        assert_eq!(now(&carried, id).now, FULL);
    }
    assert!(repairable(&carried, &place).is_empty(), "none is left");
    // A broken top leaves the rest of use.
    carried.wear_down(Id::for_test(3), FULL);
    let best = carried.best_carried_tool(is_awl).unwrap();
    assert_ne!(best.id, Id::for_test(3));
}
