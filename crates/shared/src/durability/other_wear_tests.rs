use super::*;
use crate::dungeon::Cell;
use crate::id::Id;
use crate::item::{Holder, Inventory, Item, ItemKind, Placed, Quality, Rotation};

fn worn_to(mut item: Item, now: u16) -> Item {
    item.condition = Condition::new(now, FULL);
    item
}

#[test]
fn a_worn_tool_works_worse_and_a_broken_one_not_at_all() {
    let saw = Item::new(Id::for_test(1), ItemKind::Saw);
    assert_eq!(saw.tool_quality(), Some(Quality::Common));
    // 75% condition still works at 94%: no step lost.
    assert_eq!(
        worn_to(saw.clone(), 7_500).tool_quality(),
        Some(Quality::Common)
    );
    // 40% works at 64%: a step worse.
    assert_eq!(
        worn_to(saw.clone(), 4_000).tool_quality(),
        Some(Quality::Poor)
    );
    assert_eq!(worn_to(saw, 0).tool_quality(), None, "broken");
}

#[test]
fn tools_wear_a_little_less_the_better_they_are() {
    let mut saw = Item::new(Id::for_test(1), ItemKind::Saw);
    assert_eq!(saw.tool_wear(), TOOL_WEAR);
    saw.quality = Some(Quality::Rare);
    assert!(saw.tool_wear() < TOOL_WEAR);
}

#[test]
fn the_best_usable_tool_is_found_and_worn() {
    let broken = worn_to(Item::new(Id::for_test(1), ItemKind::Saw), 0);
    let mut good = Item::new(Id::for_test(2), ItemKind::Saw);
    good.quality = Some(Quality::Uncommon);
    let items = [broken.clone(), good.clone()];
    let is_saw = |item: &Item| item.kind == ItemKind::Saw;
    assert_eq!(
        best_tool(items.iter(), is_saw).map(|it| it.id),
        Some(good.id)
    );
    assert!(best_tool([broken].iter(), is_saw).is_none());
    let mut inventory = Inventory::default();
    inventory.items.push(Placed {
        item: good.clone(),
        x: 0,
        y: 0,
        rotation: Rotation::default(),
    });
    assert!(inventory.wear_carried_tool(is_saw));
    assert!(inventory.find(good.id).unwrap().condition.now < FULL);
}

#[test]
fn ground_is_known_by_its_cell() {
    assert_eq!(Ground::of(Cell::Grass, false), Ground::Soft);
    assert_eq!(Ground::of(Cell::Floor, false), Ground::Bare);
    assert_eq!(Ground::of(Cell::Floor, true), Ground::Rough);
    assert_eq!(Ground::of(Cell::Cobblestone, true), Ground::Road);
    assert_eq!(Ground::of(Cell::Shallows, false), Ground::Wet);
}

#[test]
fn footwear_wears_by_the_ground_under_it() {
    let boots = Item::new(Id::for_test(1), ItemKind::Boots);
    let bare = footwear_wear(&boots, Ground::Bare);
    assert!(bare > 0);
    assert_eq!(footwear_wear(&boots, Ground::Soft) * 5, bare, "grass 0.2×");
    assert_eq!(
        footwear_wear(&boots, Ground::Road) * 2,
        bare * 3,
        "roads 1.5×"
    );
    assert_eq!(
        footwear_wear(&boots, Ground::Rough) * 2,
        bare * 5,
        "stone 2.5×"
    );
    // Only footwear wears by walking.
    let tunic = Item::new(Id::for_test(2), ItemKind::Tunic);
    assert_eq!(footwear_wear(&tunic, Ground::Rough), 0);
}

#[test]
fn small_wear_is_owed_until_a_whole_hundredth() {
    let boots = worn_to(Item::new(Id::for_test(1), ItemKind::Boots), FULL - 5);
    let mut inventory = Inventory::default();
    inventory.worn.push(boots.clone());
    let mut owed = WearOwed::default();
    assert!(!owed.wear(&mut inventory, boots.id, 600).changed);
    assert_eq!(inventory.find(boots.id).unwrap().condition.now, FULL - 5);
    let worn = owed.wear(&mut inventory, boots.id, 600);
    assert!(worn.changed && !worn.seen);
    assert_eq!(inventory.find(boots.id).unwrap().condition.now, FULL - 6);
    let worn = owed.wear(&mut inventory, boots.id, 20_000);
    assert!(worn.seen, "a tenth of a percent shows");
}

#[test]
fn clothes_wear_while_worn_and_bags_while_carried() {
    let tunic = Item::new(Id::for_test(1), ItemKind::Tunic);
    assert_eq!(time_wear(&tunic, false, 60), 0, "clothes only while worn");
    assert_eq!(time_wear(&tunic, true, 60), TIME_WEAR * 60);
    let saw = Item::new(Id::for_test(2), ItemKind::Saw);
    assert_eq!(time_wear(&saw, true, 60), 0, "tools wear by use");
    let mut inventory = Inventory::default();
    inventory.worn.push(tunic.clone());
    let mut owed = WearOwed::default();
    assert!(inventory.wear_with_time(&mut owed, 3_600).changed);
    assert!(inventory.find(tunic.id).unwrap().condition.now < FULL);
}

#[test]
fn worn_bags_slow_moves_up_to_four_times() {
    assert_eq!(slowed_percent(FULL), 100);
    assert_eq!(slowed_percent(FULL / 2), 200);
    assert_eq!(slowed_percent(FULL / 10), MOST_SLOWED);
    assert_eq!(slowed_percent(0), MOST_SLOWED, "a broken bag still opens");
}

#[test]
fn moving_within_a_grid_costs_no_bag_time() {
    let inventory = Inventory::default();
    let nothing = Id::for_test(9);
    assert_eq!(inventory.bag_move_cost(nothing, Holder::Inventory), 0);
}
