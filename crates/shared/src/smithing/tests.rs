//! Smithing's data (smithing plan PR 1).

use super::*;
use crate::crafting_bench::{Craft, FORGE_TOOLS};
use crate::creature::Size;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Limits, give_commission};
use crate::material::{Category, Material};
use crate::skill::{SkillId, Skills};
use crate::stock::Stock;

fn made(name: &str) -> Item {
    let mut item = Item::new(Id::for_test(1), ItemKind::CopperCoin);
    assert!(
        give_commission(&mut item, name, Size::Medium, &Limits::NONE),
        "{name}"
    );
    item
}

#[test]
fn smithing_has_its_six_sub_skills() {
    let smithing = SkillId::find(SMITHING).expect("smithing");
    for path in GENERAL.into_iter().chain(PRODUCTS) {
        let skill = SkillId::find(path).unwrap_or_else(|| panic!("{path}"));
        assert_eq!(skill.parent(), Some(smithing), "{path}");
    }
    assert_eq!(smithing.children().len(), 6);
}

#[test]
fn practice_saved_on_the_old_leaves_stays_there() {
    let saved = r#"[("crafting/smithing/weapons", 1000, 1000, 0, 0), ("crafting/smithing/armour", 2000, 2000, 0, 0), ("crafting/smithing/tools", 3000, 3000, 0, 0)]"#;
    let skills: Skills = ron::from_str(saved).expect("reads");
    for (path, practice) in PRODUCTS.into_iter().zip([1000, 2000, 3000]) {
        let skill = SkillId::find(path).expect("found");
        assert_eq!(skills.practice(skill), practice, "{path}");
    }
}

#[test]
fn every_step_draws_on_general_skills_and_needs_smithing_tools() {
    for step in Step::ALL {
        assert_eq!(
            step.index(),
            Step::ALL.iter().position(|&s| s == step).unwrap()
        );
        assert!(!step.skills().is_empty(), "{}", step.name());
        assert!(step.skills().iter().all(|path| GENERAL.contains(path)));
        for &kind in step.tools() {
            assert!(kind.def().weight > 0, "{kind:?}");
        }
    }
    // Every general skill is used somewhere.
    for path in GENERAL {
        assert!(Step::ALL.iter().any(|step| step.skills().contains(&path)));
    }
    assert!(Step::Forge.is_hot() && Step::Harden.is_hot() && Step::Found.is_hot());
    assert!(!Step::Draw.is_hot() && !Step::Finish.is_hot() && !Step::Fit.is_hot());
}

#[test]
fn the_forge_holds_its_three_tools() {
    assert!(Craft::Forge.is_fired() && Craft::Forge.is_stone());
    assert!(!Craft::Forge.is_hearth(), "no cooking on it");
    assert_eq!(Craft::Forge.length(), 2);
    for kind in FORGE_TOOLS {
        assert!(Craft::Forge.takes(kind));
    }
    assert!(!Craft::Forge.takes(ItemKind::SmallAnvil), "carried");
    assert!(!Craft::Forge.takes(ItemKind::Tongs), "carried");
}

#[test]
fn every_metal_asks_its_own_skill_and_magical_ones_more() {
    let skill = |metal| metal_needs(metal).expect("a metal").skill;
    assert_eq!(skill(Material::Tin), 0);
    assert!(skill(Material::Copper) < skill(Material::Bronze));
    assert!(skill(Material::Iron) < skill(Material::Steel));
    assert!(skill(Material::Steel) < skill(Material::Mithril));
    assert!(skill(Material::Mithril) < skill(Material::Adamantine));
    let mithril = metal_needs(Material::Mithril).unwrap();
    assert_eq!(
        (mithril.tools, mithril.always_lit),
        (Some(Quality::Rare), false)
    );
    let adamantine = metal_needs(Material::Adamantine).unwrap();
    assert_eq!(
        (adamantine.tools, adamantine.always_lit),
        (Some(Quality::Epic), true)
    );
    assert_eq!(metal_needs(Material::Oak), None);
    for metal in Material::ALL {
        let is_metal = metal.category() == Category::Metal;
        assert_eq!(metal_needs(metal).is_some(), is_metal, "{metal:?}");
    }
}

#[test]
fn tin_and_zinc_come_as_ingots() {
    for metal in [Material::Tin, Material::Zinc] {
        assert_eq!(metal.category(), Category::Metal);
        assert!(Stock::Ingot.takes(metal), "{metal:?}");
    }
}

#[test]
fn a_smiths_hammer_is_blunt_weapons_hammer_or_sledge() {
    assert!(is_smiths_hammer(&made("Hammer")));
    assert!(is_smiths_hammer(&made("Sledgehammer")));
    assert!(!is_smiths_hammer(&made("Mallet")));
}

#[test]
fn alchemys_crucible_loads_as_the_cupel() {
    let kind: ItemKind = ron::from_str("Crucible").expect("reads");
    assert_eq!(kind, ItemKind::Cupel);
    let apparatus: crate::alchemy::Apparatus = ron::from_str("Crucible").expect("reads");
    assert_eq!(apparatus, crate::alchemy::Apparatus::Cupel);
    assert_eq!(ItemKind::Cupel.def().name, "Cupel");
    assert_eq!(ItemKind::SmithsCrucible.def().name, "Crucible");
}
