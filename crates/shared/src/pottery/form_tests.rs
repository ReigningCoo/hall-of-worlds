//! Forming (glass and pottery plan PR 3).

use super::*;
use crate::craft::{CERTAIN, Draft};
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::RollRequest;
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};
use crate::vessel::VesselKind;

pub(super) fn clay(body: Material, grams: u32) -> Item {
    let form = StockForm {
        stock: Stock::Clay,
        material: body,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(7), None)
}

pub(super) fn steps(tools: &[Tool]) -> Vec<PotStep> {
    (tools.iter())
        .map(|&tool| PotStep {
            tool,
            quality: tool.item().map(|_| Quality::Common),
        })
        .collect()
}

pub(super) fn vessel_draft(vessel: VesselKind) -> Draft {
    let request = RollRequest {
        vessel: Some(vessel),
        ..RollRequest::NONE
    };
    Draft::new(ItemKind::Vessel, None, request)
}

fn forming<'a>(draft: &'a Draft, row: &'a [PotStep], lump: &'a Item, grog: u32) -> Forming<'a> {
    Forming {
        draft,
        steps: row,
        clay: lump,
        sand: 0,
        grog,
        wheel: true,
    }
}

pub(super) fn skilled(percent: u32) -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(POTTERY).unwrap(), percent);
    skills
}

pub(super) const FULL: [Tool; 3] = [Tool::WedgingWire, Tool::Wheel, Tool::TurningTool];

#[test]
fn clay_makes_its_products_and_nothing_else() {
    let lump = clay(Material::Stoneware, 20_000);
    let row = steps(&FULL);
    for product in PRODUCTS {
        let request = RollRequest {
            vessel: product.vessel,
            ..RollRequest::NONE
        };
        let draft = Draft::new(product.kind, None, request);
        assert_eq!(forming(&draft, &row, &lump, 5).check(), Ok(&product));
    }
    let goblet = vessel_draft(VesselKind::Goblet);
    assert_eq!(
        forming(&goblet, &row, &lump, 5).check(),
        Err(FormRefused::NotMade)
    );
    assert_eq!(CLAY_VESSELS.len(), 4);
}

#[test]
fn throwing_needs_a_wheel_its_tools_in_order_and_clay() {
    let lump = clay(Material::Earthenware, 5000);
    let jug = vessel_draft(VesselKind::Jug);
    let row = steps(&FULL);
    let away = Forming {
        wheel: false,
        ..forming(&jug, &row, &lump, 1)
    };
    assert_eq!(away.check(), Err(FormRefused::NoWheel));
    let backwards = steps(&[Tool::Wheel, Tool::WedgingWire]);
    assert_eq!(
        forming(&jug, &backwards, &lump, 1).check(),
        Err(FormRefused::Order)
    );
    let fired = steps(&[Tool::Wheel, Tool::Kiln]);
    assert_eq!(
        forming(&jug, &fired, &lump, 0).check(),
        Err(FormRefused::Order)
    );
    let untrimmed = steps(&[Tool::WedgingWire, Tool::Wheel]);
    assert_eq!(
        forming(&jug, &untrimmed, &lump, 1).check(),
        Err(FormRefused::MissingTool(Tool::TurningTool))
    );
    let cup = vessel_draft(VesselKind::Cup);
    assert!(forming(&cup, &untrimmed, &lump, 1).check().is_ok());
    let not_clay = crate::glassblowing::glass_piece(
        crate::glass::GlassColour::Clear,
        5000,
        Quality::Common,
        Id::for_test(8),
        None,
    );
    assert_eq!(
        forming(&cup, &untrimmed, &not_clay, 1).check(),
        Err(FormRefused::WrongClay)
    );
}

#[test]
fn the_body_is_the_clays_and_temper_is_one_wedged_in() {
    let lump = clay(Material::Earthenware, 5000);
    let row = steps(&FULL);
    let stoneware = Draft::new(
        ItemKind::Bowl,
        None,
        RollRequest {
            material: Some(Material::Stoneware),
            ..RollRequest::NONE
        },
    );
    assert_eq!(
        forming(&stoneware, &row, &lump, 1).check(),
        Err(FormRefused::WrongClay)
    );
    let oak = Draft::new(
        ItemKind::Bowl,
        None,
        RollRequest {
            material: Some(Material::Oak),
            ..RollRequest::NONE
        },
    );
    assert_eq!(
        forming(&oak, &row, &lump, 1).check(),
        Err(FormRefused::NotCeramic)
    );
    let cup = vessel_draft(VesselKind::Cup);
    let both = Forming {
        sand: 1,
        ..forming(&cup, &row, &lump, 1)
    };
    assert_eq!(both.check(), Err(FormRefused::TwoTempers));
    let unwedged = steps(&[Tool::Wheel]);
    assert_eq!(
        forming(&cup, &unwedged, &lump, 1).check(),
        Err(FormRefused::WrongTemper)
    );
}

#[test]
fn refractory_wares_take_grog_and_only_grog() {
    let lump = clay(Material::Stoneware, 5000);
    let row = steps(&[Tool::WedgingWire, Tool::Wheel]);
    let crucible = Draft::new(ItemKind::SmithsCrucible, None, RollRequest::NONE);
    assert_eq!(
        forming(&crucible, &row, &lump, 0).check(),
        Err(FormRefused::NeedsGrog)
    );
    let sanded = Forming {
        sand: 1,
        ..forming(&crucible, &row, &lump, 0)
    };
    assert_eq!(sanded.check(), Err(FormRefused::WrongTemper));
    assert!(forming(&crucible, &row, &lump, 1).check().is_ok());
}

#[test]
fn temper_wedging_and_porcelain_move_quality() {
    let earthen = clay(Material::Earthenware, 5000);
    let cup = vessel_draft(VesselKind::Cup);
    let row = steps(&[Tool::WedgingWire, Tool::Wheel]);
    assert_eq!(form_steps(&forming(&cup, &row, &earthen, 1)), 0);
    assert_eq!(
        form_steps(&forming(&cup, &row, &earthen, 0)),
        UNTEMPERED_STEPS
    );
    let thrown = steps(&[Tool::Wheel]);
    assert_eq!(
        form_steps(&forming(&cup, &thrown, &earthen, 0)),
        UNTEMPERED_STEPS + UNWEDGED_STEPS
    );
    let porcelain = clay(Material::Porcelain, 5000);
    assert_eq!(
        form_steps(&forming(&cup, &row, &porcelain, 0)),
        PORCELAIN_STEPS
    );
    assert_eq!(
        form_materials(&forming(&cup, &row, &porcelain, 0)),
        Quality::Uncommon
    );
}

#[test]
fn not_wedging_halves_the_chance_once_more() {
    let lump = clay(Material::Earthenware, 5000);
    let cup = vessel_draft(VesselKind::Cup);
    let wedged = steps(&[Tool::WedgingWire, Tool::Wheel]);
    let thrown = steps(&[Tool::Wheel]);
    // Two steps allowed at 4% (⌈√4⌉), so only the halving tells them apart.
    let skills = skilled(4);
    let one = plan_forming(&forming(&cup, &wedged, &lump, 1), &skills);
    let other = plan_forming(&forming(&cup, &thrown, &lump, 0), &skills);
    assert!(other.chance < one.chance, "{} {}", other.chance, one.chance);
    let master = plan_forming(&forming(&cup, &wedged, &lump, 1), &skilled(100));
    assert!(master.chance >= CERTAIN);
    assert_eq!(master.history.bench_roots.len(), 1, "the wheel's");
}

#[test]
fn forming_takes_clay_and_temper_and_gives_greenware() {
    let lump = clay(Material::Stoneware, 20_000);
    let jug = vessel_draft(VesselKind::Jug);
    let row = steps(&FULL);
    let making = forming(&jug, &row, &lump, 9);
    let piece = Id::for_test(40);
    let used = clay_use(&making, piece).expect("enough");
    let fired = fired_grams(&jug, Material::Stoneware, piece).unwrap();
    assert!(used.clay.taken() > fired);
    assert_eq!(used.temper, used.clay.taken().div_ceil(CLAY_PER_TEMPER));
    let planned = plan_forming(&making, &skilled(100));
    let made = form(
        &making,
        used,
        planned.history,
        planned.quality,
        (piece, piece),
        None,
    )
    .unwrap();
    let work = made.work().expect("a work piece");
    assert!(work.is_greenware());
    assert_eq!(work.becomes, ItemKind::Vessel);
    assert_eq!(made.name(), "Greenware Stoneware Jug");
    let little = clay(Material::Stoneware, 10);
    assert_eq!(
        clay_use(&forming(&jug, &row, &little, 9), piece),
        Err(FormRefused::TooLittle)
    );
    let short = forming(&jug, &row, &lump, 0);
    let sanded = Forming {
        sand: 0,
        grog: 0,
        ..short
    };
    assert!(clay_use(&sanded, piece).is_ok(), "untempered takes none");
}
