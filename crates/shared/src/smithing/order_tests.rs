//! Orders checked against what is carried and where (smithing plan PR 3):
//! tools from the Forge, carried or a town's, the Small Anvil, hot steps'
//! hammer, tongs and heat, and each kind of work.

use super::*;
use crate::craft::Draft;
use crate::crafting_bench::new_tool;
use crate::creature::Size;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{Limits, RollRequest, give_commission};
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};
use crate::woodcutting::new_kindling;

fn ingot(metal: Material, grams: u32, id: u128) -> Item {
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
    new_item(form, Quality::Common, Id::for_test(id), None)
}

fn hammer() -> Item {
    let mut item = Item::new(Id::for_test(80), ItemKind::CopperCoin);
    assert!(give_commission(
        &mut item,
        "Hammer",
        Size::Medium,
        &Limits::NONE
    ));
    item
}

/// A smith carrying a hammer, tongs and `items`.
fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let tongs = new_tool(Id::for_test(81), ItemKind::Tongs, Quality::Common);
    for item in [hammer(), tongs].into_iter().chain(items) {
        let given = inventory.give(item, StackLimits::NONE, &mut stand_ins());
        assert!(given.is_ok());
    }
    inventory
}

fn town() -> Smithy<'static> {
    Smithy {
        bench: None,
        town: true,
        heat: ForgeHeat {
            forge: true,
            lit: true,
            always_lit: true,
        },
    }
}

fn order(steps: &[Step], work: SmithWork) -> SmithingOrder {
    SmithingOrder {
        steps: steps.to_vec(),
        work,
        bench: None,
        count: 1,
    }
}

fn skills() -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(SMITHING).unwrap(), 50);
    skills
}

fn sword() -> Draft {
    Draft::new(ItemKind::Longsword, None, RollRequest::NONE)
}

#[test]
fn a_towns_forge_lends_its_anvil_but_not_the_swage_block() {
    let carried = carrying(vec![ingot(Material::Iron, 3000, 1)]);
    let shape = SmithWork::Shape {
        ingot: Id::for_test(1),
        draft: sword(),
    };
    let asked = order(&[Step::Forge, Step::Swage], shape.clone());
    let refused = carried.check_smithing(&asked, &town(), &skills());
    assert_eq!(refused.unwrap_err(), OrderRefused::NoTool(Step::Swage));
    let block = new_tool(Id::for_test(2), ItemKind::SwageBlock, Quality::Common);
    let carried = carrying(vec![ingot(Material::Iron, 3000, 1), block]);
    let checked = carried.check_smithing(&asked, &town(), &skills()).unwrap();
    assert!(matches!(
        checked.inputs,
        SmithInputs::Shape {
            blank: Blank::Blade,
            ..
        }
    ));
    assert_eq!(checked.product, Some(WEAPONSMITHING));
    assert!(checked.practised().contains(&POWER));
    assert!(checked.ticks() > 0);
}

#[test]
fn hot_steps_need_a_lit_forge_a_hammer_and_tongs() {
    let anvil = new_tool(Id::for_test(2), ItemKind::Anvil, Quality::Common);
    let a = ingot(Material::Iron, 400, 3);
    let b = ingot(Material::Steel, 400, 4);
    let weld = SmithWork::Weld {
        a: Id::for_test(3),
        b: Id::for_test(4),
        folds: 2,
    };
    let asked = order(&[Step::Weld], weld);
    let carried = carrying(vec![anvil.clone(), a.clone(), b.clone()]);
    let cold = Smithy::default();
    assert_eq!(
        carried
            .check_smithing(&asked, &cold, &skills())
            .unwrap_err(),
        OrderRefused::Smith(SmithRefused::NeedsForge(Step::Weld))
    );
    assert!(carried.check_smithing(&asked, &town(), &skills()).is_ok());
    let mut bare = Inventory::default();
    for item in [anvil, a, b] {
        assert!(bare.give(item, StackLimits::NONE, &mut stand_ins()).is_ok());
    }
    assert_eq!(
        bare.check_smithing(&asked, &town(), &skills()).unwrap_err(),
        OrderRefused::NoHammer
    );
}

#[test]
fn the_small_anvil_stands_in_for_small_pieces() {
    let small = new_tool(Id::for_test(2), ItemKind::SmallAnvil, Quality::Common);
    let carried = carrying(vec![small]);
    let worked = carried.smith_step(Step::Forge, &Smithy::default()).unwrap();
    assert!(worked.small_anvil);
    let at_town = carried.smith_step(Step::Forge, &town()).unwrap();
    assert!(!at_town.small_anvil, "a town's full anvil first");
    let weld = SmithWork::Weld {
        a: Id::for_test(3),
        b: Id::for_test(4),
        folds: 0,
    };
    let heavy = carrying(vec![
        new_tool(Id::for_test(2), ItemKind::SmallAnvil, Quality::Common),
        ingot(Material::Iron, 400, 3),
        // Not iron again: alike pieces join into one.
        ingot(Material::Steel, 400, 4),
    ]);
    let mut lit = Smithy::default();
    lit.heat = ForgeHeat {
        forge: true,
        lit: true,
        always_lit: false,
    };
    assert_eq!(
        (heavy.check_smithing(&order(&[Step::Weld], weld), &lit, &skills())).unwrap_err(),
        OrderRefused::Smith(SmithRefused::TooBigForSmallAnvil)
    );
}

#[test]
fn bronze_is_alloyed_and_iron_needs_kindling_for_steel() {
    let crucible = || new_tool(Id::for_test(2), ItemKind::SmithsCrucible, Quality::Common);
    let moulds = || new_tool(Id::for_test(5), ItemKind::Moulds, Quality::Common);
    let carried = carrying(vec![
        crucible(),
        moulds(),
        ingot(Material::Copper, 900, 3),
        ingot(Material::Tin, 100, 4),
    ]);
    let bronze = SmithWork::Alloy {
        a: Id::for_test(3),
        b: Some(Id::for_test(4)),
        kindling: None,
    };
    let checked =
        (carried.check_smithing(&order(&[Step::Found], bronze), &town(), &skills())).unwrap();
    assert!(matches!(
        checked.inputs,
        SmithInputs::Alloy {
            metal: Material::Bronze,
            ..
        }
    ));
    let kindling = new_kindling(Material::Pine, 2, Id::for_test(6), None);
    let carried = carrying(vec![
        crucible(),
        moulds(),
        ingot(Material::Iron, 1500, 3),
        kindling,
    ]);
    let steel = |kindling| SmithWork::Alloy {
        a: Id::for_test(3),
        b: None,
        kindling,
    };
    let asked = order(&[Step::Found], steel(None));
    assert_eq!(
        carried
            .check_smithing(&asked, &town(), &skills())
            .unwrap_err(),
        OrderRefused::Alloy(AlloyRefused::Kindling)
    );
    let asked = order(&[Step::Found], steel(Some(Id::for_test(6))));
    let checked = carried.check_smithing(&asked, &town(), &skills()).unwrap();
    assert!(matches!(
        checked.inputs,
        SmithInputs::Alloy {
            metal: Material::Steel,
            kindling: Some((_, 2)),
            ..
        }
    ));
}

#[test]
fn a_blank_is_finished_only_into_what_it_becomes() {
    let draft = sword();
    let piece = shaped(
        &draft,
        Material::Iron,
        20_000,
        (Default::default(), Quality::Common, Quality::Common),
        Id::for_test(7),
        None,
    );
    let grindstone = new_tool(Id::for_test(2), ItemKind::Grindstone, Quality::Common);
    let vise = new_tool(Id::for_test(3), ItemKind::Vise, Quality::Common);
    let carried = carrying(vec![piece, grindstone, vise]);
    let finish = |draft| SmithWork::Finish {
        piece: Id::for_test(7),
        draft,
        quench: None,
        copy: None,
        hilt: Hilt::default(),
    };
    let steps = [Step::Sharpen, Step::Fit];
    let asked = order(&steps, finish(draft));
    assert!(
        carried
            .check_smithing(&asked, &Smithy::default(), &skills())
            .is_ok()
    );
    let axe = Draft::new(ItemKind::Dagger, None, RollRequest::NONE);
    assert_eq!(
        (carried.check_smithing(&order(&steps, finish(axe)), &town(), &skills())).unwrap_err(),
        OrderRefused::Smith(SmithRefused::WrongPiece)
    );
}

#[test]
fn carrying_a_tool_teaches_its_steps_sub_skills() {
    let mut skills = Skills::default();
    let carried = carrying(vec![new_tool(
        Id::for_test(2),
        ItemKind::Files,
        Quality::Common,
    )]);
    assert!(learn_sub_skills(&carried, &mut skills));
    assert!(skills.knows(SkillId::find(PRECISION).unwrap()));
    assert!(!skills.knows(SkillId::find(POWER).unwrap()));
    assert!(!learn_sub_skills(&carried, &mut skills));
}
