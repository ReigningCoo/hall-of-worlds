//! Pottery's tools, sub-skills, benches and shop (glass and pottery plan
//! PR 3).

use super::*;
use crate::crafting_bench::{Craft, POTTERS_WHEEL_TOOLS, town_kiln, town_potters_wheel};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, StackLimits};
use crate::poi::PoiKind;
use crate::site::BuildingKind;
use crate::skill::{SkillId, Skills};

#[test]
fn every_sub_skill_is_in_the_tree() {
    assert!(SkillId::find(POTTERY).is_some());
    for (tool, path) in Tool::ALL.into_iter().zip(SUB_SKILLS) {
        assert_eq!(tool.sub_skill(), path, "{tool:?}");
        assert!(SkillId::find(path).is_some(), "{path}");
    }
}

#[test]
fn carried_tools_are_items_the_wheel_takes_and_the_rest_benches_own() {
    for tool in Tool::ALL {
        match (tool.item(), tool.bench()) {
            (Some(kind), None) => {
                assert!(Craft::PottersWheel.takes(kind), "{tool:?}");
                assert!(kind.def().name == tool.name(), "{tool:?}");
                let item = Item::new(Id::for_test(1), kind);
                assert_eq!(Tool::of_item(&item), Some(tool));
            }
            (None, Some(bench)) => assert!(matches!(bench, Craft::PottersWheel | Craft::Kiln)),
            other => panic!("{tool:?}: {other:?}"),
        }
    }
    assert_eq!(Craft::PottersWheel.tools(), POTTERS_WHEEL_TOOLS.to_vec());
    assert!(Craft::Kiln.tools().is_empty());
}

#[test]
fn the_wheel_is_wooden_and_the_kiln_stone_fired_and_lit_for_the_work() {
    let wheel = Craft::PottersWheel;
    assert_eq!((wheel.length(), wheel.name()), (1, "Potter's Wheel"));
    assert!(!wheel.is_fired() && !wheel.is_stone());
    let kiln = Craft::Kiln;
    assert_eq!((kiln.length(), kiln.name()), (2, "Kiln"));
    assert!(kiln.is_fired() && kiln.is_stone());
    assert!(!kiln.kept_lit() && !kiln.is_hearth());
}

#[test]
fn towns_with_a_potter_have_a_virtual_wheel_and_kiln() {
    let potter = [BuildingKind::Potter];
    assert!(town_potters_wheel(PoiKind::Town, &potter));
    assert!(town_kiln(PoiKind::Town, &potter));
    assert!(!town_kiln(PoiKind::Town, &[BuildingKind::Glassworks]));
    assert!(!town_potters_wheel(PoiKind::Castle, &potter));
}

#[test]
fn potters_sell_the_tools() {
    let sold = crate::shop::sells(BuildingKind::Potter);
    for kind in POTTERS_WHEEL_TOOLS {
        assert!(sold.iter().any(|&(it, _)| it == kind), "{kind:?}");
    }
}

#[test]
fn carrying_a_tool_teaches_its_sub_skill_once() {
    let mut carried = Inventory::default();
    let mop = Item::new(Id::for_test(2), ItemKind::GlazeMop);
    let stand_ins = &mut crate::id::stand_ins();
    (carried.give(mop, StackLimits::default(), stand_ins)).unwrap();
    let mut skills = Skills::default();
    assert!(learn_sub_skills(&carried, &mut skills));
    assert!(skills.knows(SkillId::find(GLAZING).unwrap()));
    assert!(!skills.knows(SkillId::find(FIRING).unwrap()));
    assert!(!learn_sub_skills(&carried, &mut skills), "once");
}

#[test]
fn masters_are_quicker_and_the_first_firing_dries_too() {
    let skills = Skills::default();
    assert_eq!(Tool::Kiln.seconds(&skills), 90);
    let form = [Tool::WedgingWire, Tool::Wheel, Tool::TurningTool];
    assert_eq!(form_seconds(&form, &skills), 70);
    let fire = [Tool::Kiln, Tool::GlazeMop, Tool::Kiln];
    assert_eq!(fire_seconds(&fire, &skills), 200 + DRYING_SECONDS);
    let mut master = Skills::default();
    master.set_percent(SkillId::find(THROWING).unwrap(), 100);
    assert!(Tool::Wheel.seconds(&master) < 30);
}
