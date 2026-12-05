//! Blowing (glass and pottery plan PR 2).

use super::*;
use crate::craft::{CERTAIN, Draft};
use crate::creature::CreatureKind;
use crate::glass::GlassColour;
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Field, ItemForm, RollRequest};
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::vessel::VesselKind;

fn glass(colour: GlassColour, grams: u32) -> Item {
    glass_piece(colour, grams, Quality::Common, Id::for_test(7), None)
}

fn steps(tools: &[Tool]) -> Vec<GlassStep> {
    (tools.iter())
        .map(|&tool| GlassStep {
            tool,
            quality: tool.item().map(|_| Quality::Common),
        })
        .collect()
}

fn vessel_draft(vessel: VesselKind) -> Draft {
    let request = RollRequest {
        vessel: Some(vessel),
        ..RollRequest::NONE
    };
    Draft::new(ItemKind::Vessel, None, request)
}

fn blowing<'a>(draft: &'a Draft, row: &'a [GlassStep], piece: &'a Item) -> Blowing<'a> {
    Blowing {
        draft,
        steps: row,
        glass: piece,
        mould: false,
        furnace: true,
    }
}

fn skilled(percent: u32) -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(GLASSBLOWING).unwrap(), percent);
    skills
}

const FULL: [Tool; 4] = [Tool::BlowingIron, Tool::Jacks, Tool::Pontil, Tool::Lehr];

#[test]
fn glass_makes_its_products_and_nothing_else() {
    let piece = glass(GlassColour::Clear, 5000);
    let row = steps(&FULL);
    for product in PRODUCTS {
        let request = RollRequest {
            vessel: product.vessel,
            ..RollRequest::NONE
        };
        let draft = Draft::new(product.kind, None, request);
        assert_eq!(blowing(&draft, &row, &piece).check(), Ok(&product));
    }
    let tankard = vessel_draft(VesselKind::Tankard);
    assert_eq!(
        blowing(&tankard, &row, &piece).check(),
        Err(BlowRefused::NotMade)
    );
    let sword = Draft::new(ItemKind::Sword, None, RollRequest::NONE);
    assert_eq!(
        blowing(&sword, &row, &piece).check(),
        Err(BlowRefused::NotMade)
    );
    assert_eq!(GLASS_VESSELS.len(), PRODUCTS.len() - 5);
}

#[test]
fn steps_go_in_order_and_need_their_tools() {
    let piece = glass(GlassColour::Clear, 5000);
    let goblet = vessel_draft(VesselKind::Goblet);
    let backwards = steps(&[Tool::Jacks, Tool::BlowingIron, Tool::Pontil]);
    let refused = blowing(&goblet, &backwards, &piece).check();
    assert_eq!(refused, Err(BlowRefused::Order));
    let no_foot = steps(&[Tool::BlowingIron, Tool::Jacks]);
    let refused = blowing(&goblet, &no_foot, &piece).check();
    assert_eq!(refused, Err(BlowRefused::MissingTool(Tool::Pontil)));
    let cup = vessel_draft(VesselKind::Cup);
    assert!(
        blowing(&cup, &no_foot, &piece).check().is_ok(),
        "a cup has no foot"
    );
    let pot = steps(&[Tool::GlassPot, Tool::BlowingIron, Tool::Jacks]);
    assert_eq!(blowing(&cup, &pot, &piece).check(), Err(BlowRefused::Order));
}

#[test]
fn a_mould_needs_no_jacks_and_a_furnace_is_always_needed() {
    let piece = glass(GlassColour::Clear, 5000);
    let bottle = Draft::new(ItemKind::Bottle, None, RollRequest::NONE);
    let iron = steps(&[Tool::BlowingIron]);
    let free = blowing(&bottle, &iron, &piece);
    assert_eq!(free.check(), Err(BlowRefused::MissingTool(Tool::Jacks)));
    let moulded = Blowing {
        mould: true,
        ..free
    };
    assert!(moulded.check().is_ok());
    let cold = Blowing {
        furnace: false,
        ..moulded
    };
    assert_eq!(cold.check(), Err(BlowRefused::NoFurnace));
}

#[test]
fn only_glass_is_blown() {
    let row = steps(&FULL);
    let iron = crate::stock::new_item(
        crate::stock::StockForm {
            stock: crate::stock::Stock::Ingot,
            material: Material::Iron,
            source: None,
            weave: None,
            grams: 5000,
            wood: None,
            pattern: None,
            textile: None,
        },
        Quality::Common,
        Id::for_test(8),
        None,
    );
    let retort = Draft::new(ItemKind::Retort, None, RollRequest::NONE);
    assert_eq!(
        blowing(&retort, &row, &iron).check(),
        Err(BlowRefused::WrongGlass)
    );
    let copper = RollRequest {
        material: Some(Material::Copper),
        ..RollRequest::NONE
    };
    let copper = Draft::new(ItemKind::Retort, None, copper);
    let piece = glass(GlassColour::Clear, 5000);
    assert_eq!(
        blowing(&copper, &row, &piece).check(),
        Err(BlowRefused::NotGlass)
    );
}

#[test]
fn leaving_out_the_lehr_costs_chance_and_quality() {
    let piece = glass(GlassColour::Clear, 5000);
    let cup = vessel_draft(VesselKind::Cup);
    let skills = skilled(100);
    let annealed_row = steps(&[Tool::BlowingIron, Tool::Jacks, Tool::Lehr]);
    let annealed = plan_blowing(&blowing(&cup, &annealed_row, &piece), &skills);
    assert!(annealed.chance >= CERTAIN);
    let strained_row = steps(&[Tool::BlowingIron, Tool::Jacks]);
    let strained = plan_blowing(&blowing(&cup, &strained_row, &piece), &skills);
    assert!(strained.chance < annealed.chance);
    assert!(strained.quality < annealed.quality || strained.quality == Quality::Poor);
    let lehr = annealed
        .history
        .bench_roots
        .iter()
        .any(|&(c, _)| c == Craft::GlassFurnace);
    assert!(lehr, "the lehr is the furnace's own");
}

#[test]
fn green_glass_and_moulds_are_plainer() {
    let cup = vessel_draft(VesselKind::Cup);
    let row = steps(&[Tool::BlowingIron, Tool::Jacks, Tool::Lehr]);
    let clear = glass(GlassColour::Clear, 5000);
    let green = glass(GlassColour::Green, 5000);
    assert_eq!(glass_steps(&blowing(&cup, &row, &clear)), 0);
    assert_eq!(glass_steps(&blowing(&cup, &row, &green)), GREEN_STEPS);
    let moulded = Blowing {
        mould: true,
        ..blowing(&cup, &row, &clear)
    };
    assert_eq!(glass_steps(&moulded), MOULD_STEPS);
}

#[test]
fn the_blowing_iron_decides_a_vessels_kind_and_nothing_is_filled() {
    let goblet = vessel_draft(VesselKind::Goblet);
    assert_eq!(
        OPTIONS.tool_for(ItemKind::Vessel, Field::Vessel),
        Some(ItemKind::BlowingIron)
    );
    let kept = request_for(&goblet, &[Tool::BlowingIron]);
    assert_eq!(kept.vessel, Some(VesselKind::Goblet));
    assert_eq!(request_for(&goblet, &[Tool::Jacks]).vessel, None);
}

#[test]
fn blowing_makes_an_empty_glass_vessel_and_gives_the_moil_back() {
    let piece = glass(GlassColour::Blue, 5000);
    let jug = vessel_draft(VesselKind::Jug);
    let row = steps(&FULL);
    let made = blowing(&jug, &row, &piece);
    let product = made.check().unwrap();
    assert_eq!(product.kind, ItemKind::Vessel);
    let work_piece = Id::for_test(20);
    let used = glass_use(&made, work_piece).unwrap();
    assert_eq!(used.waste_percent, MOIL_PERCENT);
    let planned = plan_blowing(&made, &skilled(100));
    let mut ids = stand_ins();
    let blown = blow(
        &made,
        used,
        planned.history,
        Quality::Common,
        CreatureKind::Human,
        work_piece,
        None,
        &mut ids,
    )
    .unwrap();
    let Some(ItemForm::Vessel(vessel)) = &blown.item.form else {
        panic!("a vessel");
    };
    assert_eq!(vessel.vessel, VesselKind::Jug);
    assert!(vessel.liquid.is_none());
    assert_eq!(blown.item.made_of(), Some(Material::Glass));
    assert_eq!(
        blown.item.finish(),
        Some(crate::ware::Finish::Glass(GlassColour::Blue)),
        "it keeps its glass's colour"
    );
    assert_eq!(blown.item.own_weight(), used.grams);
    let cullet = blown.cullet.unwrap();
    assert_eq!(
        cullet.stock().unwrap().glass_colour(),
        Some(GlassColour::Blue)
    );
    assert_eq!(cullet.stock().unwrap().grams, used.taken() - used.grams);
}

#[test]
fn too_little_glass_is_refused() {
    let piece = glass(GlassColour::Clear, 10);
    let retort = Draft::new(ItemKind::Retort, None, RollRequest::NONE);
    let row = steps(&FULL);
    let made = blowing(&retort, &row, &piece);
    assert_eq!(
        glass_use(&made, Id::for_test(21)),
        Err(BlowRefused::TooLittle)
    );
}

#[test]
fn a_blown_retort_bottle_and_cup_are_glass() {
    for draft in [
        Draft::new(ItemKind::Retort, None, RollRequest::NONE),
        Draft::new(ItemKind::Bottle, None, RollRequest::NONE),
        vessel_draft(VesselKind::Cup),
    ] {
        let piece = glass(GlassColour::Clear, 9000);
        let row = steps(&FULL);
        let made = blowing(&draft, &row, &piece);
        let used = glass_use(&made, Id::for_test(22)).unwrap();
        let mut ids = stand_ins();
        let blown = blow(
            &made,
            used,
            Default::default(),
            Quality::Common,
            CreatureKind::Human,
            Id::for_test(22),
            None,
            &mut ids,
        )
        .unwrap();
        assert_eq!(blown.item.kind, draft.kind);
        assert_eq!(
            blown.item.made_of(),
            Some(Material::Glass),
            "{:?}",
            draft.kind
        );
    }
}

use crate::crafting_bench::Craft;
