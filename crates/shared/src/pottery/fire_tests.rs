//! Firing and glazing (glass and pottery plan PR 3).

use super::form_tests::{FULL, clay, skilled, steps, vessel_draft};
use super::*;
use crate::alchemy::new_salt;
use crate::clay::{Glaze, new_glaze};
use crate::craft::{Draft, finish_seed};
use crate::creature::CreatureKind;
use crate::glass::{Colourant, new_colourant};
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::RollRequest;
use crate::material::Material;
use crate::vessel::VesselKind;

/// A Greenware pot of `body` formed from `draft`, its id 40.
pub(super) fn greenware(draft: &Draft, body: Material) -> Item {
    let lump = clay(body, 20_000);
    let tools: &[Tool] = match Product::of(draft).unwrap().turned {
        true => &FULL,
        false => &[Tool::WedgingWire, Tool::Wheel],
    };
    let row = steps(tools);
    let forming = Forming {
        draft,
        steps: &row,
        clay: &lump,
        sand: 0,
        grog: 9,
        wheel: true,
    };
    let piece = Id::for_test(40);
    let used = clay_use(&forming, piece).unwrap();
    let planned = plan_forming(&forming, &skilled(100));
    form(
        &forming,
        used,
        planned.history,
        planned.quality,
        (piece, piece),
        None,
    )
    .unwrap()
}

fn firing<'a>(
    draft: &'a Draft,
    row: &'a [PotStep],
    pot: &'a Item,
    glaze: Option<&'a Item>,
) -> Firing<'a> {
    Firing {
        draft,
        steps: row,
        greenware: pot,
        glaze,
        colourant: None,
        kiln: true,
    }
}

const GLAZED: [Tool; 3] = [Tool::Kiln, Tool::GlazeMop, Tool::Kiln];

fn ash(count: u32) -> Item {
    let mut item = Item::new(Id::for_test(50), ItemKind::Ash);
    item.count = count;
    item
}

#[test]
fn a_bisque_firing_alone_makes_the_pot_of_its_body() {
    let cup = vessel_draft(VesselKind::Cup);
    let pot = greenware(&cup, Material::Earthenware);
    let row = steps(&[Tool::Kiln]);
    let fire_it = firing(&cup, &row, &pot, None);
    assert!(fire_it.check().is_ok());
    assert_eq!(fire_use(&fire_it), Ok(GlazeUse::default()));
    assert_eq!(fire_steps(&fire_it), UNGLAZED_STEPS, "a cup seeps");
    let mut ids = stand_ins();
    let made = fire(
        &fire_it,
        Quality::Common,
        CreatureKind::Human,
        None,
        &mut || ids(),
    )
    .unwrap();
    assert_eq!(made.kind, ItemKind::Vessel);
    assert_eq!(made.made_of(), Some(Material::Earthenware));
    assert_eq!(made.finish(), None, "unglazed");
    let grams = fired_grams(&cup, Material::Earthenware, pot.id).unwrap();
    assert_eq!(made.own_weight(), grams);
    assert_eq!(finish_seed(pot.id), finish_seed(Id::for_test(40)));
}

#[test]
fn firing_needs_greenware_of_the_draft_and_a_lit_kiln() {
    let cup = vessel_draft(VesselKind::Cup);
    let pot = greenware(&cup, Material::Earthenware);
    let row = steps(&[Tool::Kiln]);
    let cold = Firing {
        kiln: false,
        ..firing(&cup, &row, &pot, None)
    };
    assert_eq!(cold.check(), Err(FireRefused::NoKiln));
    let bowl = Draft::new(ItemKind::Bowl, None, RollRequest::NONE);
    assert_eq!(
        firing(&bowl, &row, &pot, None).check(),
        Err(FireRefused::OtherKind)
    );
    let lump = clay(Material::Earthenware, 500);
    assert_eq!(
        firing(&cup, &row, &lump, None).check(),
        Err(FireRefused::NotGreenware)
    );
    let wheel = steps(&[Tool::Kiln, Tool::Wheel]);
    assert_eq!(
        firing(&cup, &wheel, &pot, None).check(),
        Err(FireRefused::Order)
    );
}

#[test]
fn a_glaze_is_mopped_on_and_fired_again() {
    let jug = vessel_draft(VesselKind::Jug);
    let pot = greenware(&jug, Material::Stoneware);
    let lead = new_glaze(Glaze::Lead, 5, Id::for_test(51), None);
    let full = steps(&GLAZED);
    let glazing = firing(&jug, &full, &pot, Some(&lead));
    assert!(glazing.check().is_ok());
    assert_eq!(glazing.glazing(), Some(Glazing::Lead { green: false }));
    let used = fire_use(&glazing).unwrap();
    assert!(used.glaze >= 1 && used.colourant == 0);
    let mut ids = stand_ins();
    let made = fire(
        &glazing,
        Quality::Common,
        CreatureKind::Human,
        None,
        &mut || ids(),
    )
    .unwrap();
    assert_eq!(
        made.finish(),
        Some(crate::ware::Finish::Glaze(Glazing::Lead { green: false })),
        "it keeps its glaze"
    );
    let once = steps(&[Tool::Kiln, Tool::GlazeMop]);
    assert_eq!(
        firing(&jug, &once, &pot, Some(&lead)).check(),
        Err(FireRefused::MissingTool(Tool::Kiln))
    );
    let unmopped = steps(&[Tool::Kiln, Tool::Kiln]);
    assert_eq!(
        firing(&jug, &unmopped, &pot, Some(&lead)).check(),
        Err(FireRefused::MissingTool(Tool::GlazeMop))
    );
    assert_eq!(
        firing(&jug, &full, &pot, None).check(),
        Err(FireRefused::NoGlaze)
    );
    let one = new_glaze(Glaze::Lead, 1, Id::for_test(52), None);
    let heavy = Draft::new(ItemKind::MortarAndPestle, None, RollRequest::NONE);
    let mortar = greenware(&heavy, Material::Stoneware);
    let needed = fire_use(&firing(&heavy, &full, &mortar, Some(&one)));
    let grams = fired_grams(&heavy, Material::Stoneware, mortar.id).unwrap();
    match Glazing::Tin.needed(grams) > 1 {
        true => assert_eq!(needed, Err(FireRefused::TooLittleGlaze)),
        false => assert!(needed.is_ok()),
    }
}

#[test]
fn copper_turns_lead_green_and_nothing_else() {
    let jug = vessel_draft(VesselKind::Jug);
    let pot = greenware(&jug, Material::Earthenware);
    let full = steps(&GLAZED);
    let lead = new_glaze(Glaze::Lead, 5, Id::for_test(51), None);
    let copper = new_colourant(Colourant::CopperOxide, 1, Id::for_test(53), None);
    let green = Firing {
        colourant: Some(&copper),
        ..firing(&jug, &full, &pot, Some(&lead))
    };
    assert_eq!(green.glazing(), Some(Glazing::Lead { green: true }));
    assert_eq!(fire_use(&green).unwrap().colourant, 1);
    let tin = new_glaze(Glaze::Tin, 5, Id::for_test(54), None);
    let wrong = Firing {
        colourant: Some(&copper),
        ..firing(&jug, &full, &pot, Some(&tin))
    };
    assert_eq!(wrong.check(), Err(FireRefused::WrongGlaze));
    let cobalt = new_colourant(Colourant::Cobalt, 1, Id::for_test(55), None);
    let blue = Firing {
        colourant: Some(&cobalt),
        ..firing(&jug, &full, &pot, Some(&lead))
    };
    assert_eq!(blue.check(), Err(FireRefused::WrongGlaze));
}

#[test]
fn salt_is_thrown_in_without_a_mop_on_stoneware_only() {
    let jug = vessel_draft(VesselKind::Jug);
    let stone = greenware(&jug, Material::Stoneware);
    let salt = new_salt(50, Id::for_test(56));
    let twice = steps(&[Tool::Kiln, Tool::Kiln]);
    let salted = firing(&jug, &twice, &stone, Some(&salt));
    assert!(salted.check().is_ok());
    assert!(fire_use(&salted).unwrap().glaze >= 1);
    let mopped = steps(&GLAZED);
    assert_eq!(
        firing(&jug, &mopped, &stone, Some(&salt)).check(),
        Err(FireRefused::Order)
    );
    let earthen = greenware(&jug, Material::Earthenware);
    assert_eq!(
        firing(&jug, &twice, &earthen, Some(&salt)).check(),
        Err(FireRefused::Unsuited)
    );
}

#[test]
fn celadon_needs_stoneware_and_ash_runs() {
    let cup = vessel_draft(VesselKind::Cup);
    let full = steps(&GLAZED);
    let celadon = new_glaze(Glaze::Celadon, 5, Id::for_test(57), None);
    let earthen = greenware(&cup, Material::Earthenware);
    assert_eq!(
        firing(&cup, &full, &earthen, Some(&celadon)).check(),
        Err(FireRefused::Unsuited)
    );
    let stone = greenware(&cup, Material::Stoneware);
    let fine = firing(&cup, &full, &stone, Some(&celadon));
    assert!(fine.check().is_ok());
    assert_eq!(fire_steps(&fine), 1);
    let ashes = ash(100);
    let ashen = firing(&cup, &full, &earthen, Some(&ashes));
    assert_eq!(ashen.glazing(), Some(Glazing::Ash));
    assert_eq!(fire_steps(&ashen), -1);
}

#[test]
fn refractory_wares_are_never_glazed() {
    let cupel = Draft::new(ItemKind::Cupel, None, RollRequest::NONE);
    let pot = greenware(&cupel, Material::Earthenware);
    let lead = new_glaze(Glaze::Lead, 5, Id::for_test(51), None);
    assert_eq!(
        firing(&cupel, &steps(&GLAZED), &pot, Some(&lead)).check(),
        Err(FireRefused::Refractory)
    );
    let bisque = steps(&[Tool::Kiln]);
    assert!(firing(&cupel, &bisque, &pot, None).check().is_ok());
    let mut ids = stand_ins();
    let fire_it = firing(&cupel, &bisque, &pot, None);
    let made = fire(
        &fire_it,
        Quality::Common,
        CreatureKind::Human,
        None,
        &mut || ids(),
    )
    .unwrap();
    assert_eq!(made.kind, ItemKind::Cupel);
    assert_eq!(made.made_of(), Some(Material::Earthenware));
    assert_eq!(made.name(), "Cupel");
}

#[test]
fn firing_keeps_the_forming_history_and_starts_from_its_materials() {
    let cup = vessel_draft(VesselKind::Cup);
    let pot = greenware(&cup, Material::Porcelain);
    let tin = new_glaze(Glaze::Tin, 5, Id::for_test(54), None);
    let full = steps(&GLAZED);
    let glazing = firing(&cup, &full, &pot, Some(&tin));
    let planned = plan_firing(&glazing, &skilled(100));
    let formed = pot.work().unwrap().history.steps;
    assert_eq!(planned.history.steps, formed + 3);
    assert!(planned.quality >= Quality::Uncommon, "porcelain's step");
}
