//! Glassblowing's tools, sub-skills, bench and shop (glass and pottery plan
//! PR 2).

use super::*;
use crate::crafting_bench::{Craft, GLASS_FURNACE_TOOLS, town_glass_furnace};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, StackLimits};
use crate::poi::PoiKind;
use crate::site::BuildingKind;
use crate::skill::{SkillId, Skills};

#[test]
fn every_sub_skill_is_in_the_tree() {
    assert!(SkillId::find(GLASSBLOWING).is_some());
    for (tool, path) in Tool::ALL.into_iter().zip(SUB_SKILLS) {
        assert_eq!(tool.sub_skill(), path, "{tool:?}");
        assert!(SkillId::find(path).is_some(), "{path}");
    }
}

#[test]
fn every_tool_but_the_lehr_is_an_item_the_furnace_takes() {
    for tool in Tool::ALL {
        match tool.item() {
            Some(kind) => {
                assert!(Craft::GlassFurnace.takes(kind), "{tool:?}");
                let item = Item::new(Id::for_test(1), kind);
                assert_eq!(Tool::of_item(&item), Some(tool));
            }
            None => assert_eq!(tool, Tool::Lehr),
        }
    }
    assert_eq!(Craft::GlassFurnace.tools(), GLASS_FURNACE_TOOLS.to_vec());
}

#[test]
fn the_glass_furnace_is_stone_fired_and_lit_for_the_work() {
    let furnace = Craft::GlassFurnace;
    assert_eq!(furnace.length(), 3);
    assert!(furnace.is_fired() && furnace.is_stone());
    assert!(!furnace.kept_lit() && !furnace.is_hearth());
    assert_eq!(furnace.name(), "Glass Furnace");
}

#[test]
fn towns_with_a_glassworks_have_a_virtual_furnace() {
    assert!(town_glass_furnace(
        PoiKind::Town,
        &[BuildingKind::Glassworks]
    ));
    assert!(!town_glass_furnace(PoiKind::Town, &[BuildingKind::Potter]));
    assert!(!town_glass_furnace(
        PoiKind::Castle,
        &[BuildingKind::Glassworks]
    ));
}

#[test]
fn the_tools_are_named_and_the_blowing_iron_is_no_blowpipe() {
    assert_eq!(ItemKind::BlowingIron.def().name, "Blowing Iron");
    assert_eq!(ItemKind::GlassPot.def().name, "Glass Pot");
    assert_ne!(Tool::BlowingIron.item(), Some(ItemKind::Blowpipe));
}

#[test]
fn glassworks_sell_the_tools() {
    for kind in GLASS_FURNACE_TOOLS {
        let sold = crate::shop::sells(BuildingKind::Glassworks);
        assert!(sold.iter().any(|&(it, _)| it == kind), "{kind:?}");
    }
}

#[test]
fn carrying_a_tool_teaches_its_sub_skill_once() {
    let mut carried = Inventory::default();
    let jacks = Item::new(Id::for_test(2), ItemKind::Jacks);
    let stand_ins = &mut crate::id::stand_ins();
    (carried.give(jacks, StackLimits::default(), stand_ins)).unwrap();
    let mut skills = Skills::default();
    assert!(learn_sub_skills(&carried, &mut skills));
    assert!(skills.knows(SkillId::find(SHAPING).unwrap()));
    assert!(!skills.knows(SkillId::find(ANNEALING).unwrap()));
    assert!(!learn_sub_skills(&carried, &mut skills), "once");
}

#[test]
fn masters_are_quicker_and_bigger_melts_slower() {
    let skills = Skills::default();
    assert_eq!(Tool::Lehr.seconds(&skills), 60);
    assert_eq!(melt_seconds(1000, &skills), 90);
    assert_eq!(melt_seconds(3000, &skills), 90 + 2 * MELT_SECONDS_A_KG);
    let steps = [Tool::BlowingIron, Tool::Jacks, Tool::Lehr];
    assert_eq!(blow_seconds(&steps, &skills), 110);
    let mut master = Skills::default();
    master.set_percent(SkillId::find(ANNEALING).unwrap(), 100);
    assert!(Tool::Lehr.seconds(&master) < 60);
}
