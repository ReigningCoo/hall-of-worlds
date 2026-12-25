//! An order checked against what is carried and where (jewellery plan PR
//! 3): tools from a bench before carried ones, a town's, the Lap only at a
//! Lapidary Wheel, an abrasive carried or in its storage, heat, and what is
//! named carried once.

use super::rules_tests::{abrasive, gem, ingot};
use super::*;
use crate::craft::Draft;
use crate::crafting_bench::new_tool;
use crate::creature::Size;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{Cut, Field, Refused, RollRequest};
use crate::material::Material;
use crate::skill::Skills;

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

fn tool(kind: ItemKind, quality: Quality, id: u128) -> Item {
    new_tool(Id::for_test(id), kind, quality)
}

const HOT: Heat = Heat {
    furnace: true,
    flame: true,
};

/// A plain ring cast and hammered from the ingot `top`, not finished.
fn ring_blank(top: Id) -> JewelleryOrder {
    JewelleryOrder {
        steps: vec![(Tool::Crucible, Row::Top), (Tool::Hammer, Row::Top)],
        draft: Some(Draft::new(
            ItemKind::Ring,
            Some(Size::Medium),
            RollRequest::NONE,
        )),
        top: Some(top),
        bottom: None,
        gems: Vec::new(),
        abrasive: None,
        cut: None,
        potion: None,
        bench: None,
        count: 1,
    }
}

/// A rough stone cut at the Lap with `abrasive`.
fn cut(top: Id, abrasive: Id) -> JewelleryOrder {
    JewelleryOrder {
        steps: vec![(Tool::Lap, Row::Top)],
        draft: None,
        top: Some(top),
        abrasive: Some(abrasive),
        cut: Some(Cut::Cabochon),
        ..ring_blank(top)
    }
}

#[test]
fn carried_tools_cast_a_ring_blank_with_heat() {
    let gold = ingot(Material::Gold, 1);
    let id = gold.id;
    let inventory = carrying(vec![
        gold,
        tool(ItemKind::SmithsCrucible, Quality::Rare, 10),
        tool(ItemKind::JewellersHammer, Quality::Common, 11),
    ]);
    let skills = Skills::default();
    let cold = Jewelshop::default();
    assert_eq!(
        inventory
            .check_jewellery(&ring_blank(id), &cold, &skills)
            .err(),
        Some(JewelOrderRefused::Work(JewelRefused::NoHeat(
            Tool::Crucible
        )))
    );
    let hot = Jewelshop {
        heat: HOT,
        ..Jewelshop::default()
    };
    let checked = inventory.check_jewellery(&ring_blank(id), &hot, &skills);
    let checked = checked.unwrap();
    assert_eq!(checked.steps[0].quality, Some(Quality::Rare));
    assert!(checked.uses.top.is_some(), "the ingot's grams");
    assert!(!checked.links_chain());
    assert!(matches!(
        checked.job,
        JewelJob::Make {
            finishing: false,
            ..
        }
    ));
}

#[test]
fn a_bench_lends_its_tools_before_carried_ones_and_a_town_its_own() {
    let gold = ingot(Material::Gold, 1);
    let id = gold.id;
    let inventory = carrying(vec![
        gold,
        tool(ItemKind::SmithsCrucible, Quality::Common, 10),
    ]);
    let skills = Skills::default();
    let none = Jewelshop {
        heat: HOT,
        ..Jewelshop::default()
    };
    assert_eq!(
        inventory
            .check_jewellery(&ring_blank(id), &none, &skills)
            .err(),
        Some(JewelOrderRefused::NoTool(Tool::Hammer))
    );
    let bench_tools = [
        tool(ItemKind::SmithsCrucible, Quality::Epic, 20),
        tool(ItemKind::JewellersHammer, Quality::Uncommon, 21),
    ];
    let bench = Jewelshop {
        bench: Some(&bench_tools),
        heat: HOT,
        ..Jewelshop::default()
    };
    let checked = inventory.check_jewellery(&ring_blank(id), &bench, &skills);
    let steps = checked.unwrap().steps;
    assert_eq!(steps[0].quality, Some(Quality::Epic));
    assert_eq!(steps[1].quality, Some(Quality::Uncommon));
    let town = Jewelshop {
        town: true,
        heat: HOT,
        ..Jewelshop::default()
    };
    let checked = inventory.check_jewellery(&ring_blank(id), &town, &skills);
    let steps = checked.unwrap().steps;
    assert_eq!(steps[0].quality, Some(Quality::Common), "carried, Common");
    assert_eq!(steps[1].quality, Some(Quality::Common), "the town's");
}

#[test]
fn the_lap_cuts_only_at_a_lapidary_wheel_with_an_abrasive_carried_or_stored() {
    let rough = gem(Material::Amethyst, Cut::Uncut, Size::Medium, 1);
    let emery = abrasive(Material::Emery);
    let (rough_id, emery_id) = (rough.id, emery.id);
    let skills = Skills::default();
    let carried = carrying(vec![rough.clone(), emery.clone()]);
    let away = Jewelshop::default();
    assert_eq!(
        carried
            .check_jewellery(&cut(rough_id, emery_id), &away, &skills)
            .err(),
        Some(JewelOrderRefused::NoTool(Tool::Lap))
    );
    let wheel = Jewelshop {
        lapidary: true,
        ..Jewelshop::default()
    };
    let checked = carried.check_jewellery(&cut(rough_id, emery_id), &wheel, &skills);
    let checked = checked.unwrap();
    assert!(!checked.abrasive_stored);
    assert!(matches!(checked.job, JewelJob::Cut { .. }));
    assert_eq!(checked.steps[0].quality, None, "the wheel's own Lap");
    let only_rough = carrying(vec![rough]);
    assert_eq!(
        only_rough
            .check_jewellery(&cut(rough_id, emery_id), &wheel, &skills)
            .err(),
        Some(JewelOrderRefused::NoAbrasive)
    );
    let storage = [emery];
    let stocked = Jewelshop {
        storage: &storage,
        ..wheel
    };
    let checked = only_rough.check_jewellery(&cut(rough_id, emery_id), &stocked, &skills);
    assert!(checked.unwrap().abrasive_stored);
}

#[test]
fn nothing_is_named_twice() {
    let gold = ingot(Material::Gold, 1);
    let id = gold.id;
    let inventory = carrying(vec![gold]);
    let mut order = ring_blank(id);
    order.gems = vec![id];
    let town = Jewelshop {
        town: true,
        heat: HOT,
        ..Jewelshop::default()
    };
    assert_eq!(
        (inventory.check_jewellery(&order, &town, &Skills::default())).err(),
        Some(JewelOrderRefused::NotCarried)
    );
}

#[test]
fn something_worn_isnt_worked_on() {
    let ring = Item::new(Id::for_test(30), ItemKind::Ring);
    let id = ring.id;
    let mut inventory = carrying(vec![ring]);
    let town = Jewelshop {
        town: true,
        heat: HOT,
        ..Jewelshop::default()
    };
    let skills = Skills::default();
    let tried = |inventory: &Inventory| {
        inventory
            .check_jewellery(&ring_blank(id), &town, &skills)
            .err()
    };
    let not_carried = Some(JewelOrderRefused::NotCarried);
    assert_ne!(tried(&inventory), not_carried, "refused for what it is");
    let ring = inventory.items.pop().expect("carried").item;
    inventory.worn.push(ring);
    assert_eq!(tried(&inventory), not_carried);
}

/// Poor silver holds three settings at most: five are refused before anything
/// is used.
#[test]
fn a_ring_too_poor_for_its_settings_is_refused() {
    let mut silver = ingot(Material::Silver, 1);
    silver.quality = Some(Quality::Poor);
    let id = silver.id;
    let inventory = carrying(vec![silver]);
    let town = Jewelshop {
        town: true,
        heat: HOT,
        ..Jewelshop::default()
    };
    let asking = |settings| {
        let tools = [
            Tool::Crucible,
            Tool::Hammer,
            Tool::Blowpipe,
            Tool::Burnisher,
        ];
        let request = RollRequest {
            settings: Some(settings),
            ..RollRequest::NONE
        };
        let order = JewelleryOrder {
            steps: tools.map(|tool| (tool, Row::Top)).to_vec(),
            draft: Some(Draft::new(ItemKind::Ring, Some(Size::Medium), request)),
            ..ring_blank(id)
        };
        inventory.check_jewellery(&order, &town, &Skills::default())
    };
    let three = asking(3).unwrap();
    assert_eq!(three.planned.quality, Quality::Poor);
    let refused = JewelRefused::Request(Refused(Field::Settings));
    assert_eq!(asking(5).err(), Some(JewelOrderRefused::Work(refused)));
}
