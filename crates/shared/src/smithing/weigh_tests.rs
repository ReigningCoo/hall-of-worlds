//! Metal kept count of: a blank finished only into what it holds enough
//! for, a weld named for its stronger metal only with enough of it, and both
//! metals' worth in what is made of it.

use super::*;
use crate::craft::{Draft, Quench, roll_id};
use crate::crafting_bench::new_tool;
use crate::creature::{CreatureKind, Size};
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{ItemForm, RollRequest};
use crate::material::Material;
use crate::skill::Skills;
use crate::stock::{Stock, StockForm, new_item};
use crate::value::{each, per_kg};

fn ingot(material: Material, grams: u32, pattern: Option<Pattern>) -> Item {
    let form = StockForm {
        stock: Stock::Ingot,
        material,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(1), None)
}

fn sword(size: Size) -> Draft {
    Draft::new(ItemKind::Longsword, Some(size), RollRequest::NONE)
}

/// The blank of `draft` shaped from an ingot of `metal`, as weighed.
fn blank(draft: &Draft, metal: Material) -> Item {
    let rolls = roll_id([&ingot(metal, 9000, None)]);
    let human = CreatureKind::Human;
    let shaping = (Blank::Blade, &[Step::Forge, Step::Swage][..]);
    let grams = grams_to_shape(draft, shaping, metal, rolls, human).unwrap();
    let grams = blank_grams(Blank::Blade, grams);
    let ranks = (Default::default(), Quality::Common, Quality::Common);
    let mut piece = shaped(draft, metal, grams, ranks, Id::for_test(7), None);
    crate::craft::rolled_from(&mut piece, rolls);
    piece
}

fn finish(piece: &Item, draft: Draft) -> Result<(), OrderRefused> {
    let mut carried = Inventory::default();
    let tools = [
        new_tool(Id::for_test(82), ItemKind::Grindstone, Quality::Common),
        new_tool(Id::for_test(83), ItemKind::Vise, Quality::Common),
    ];
    for item in tools.into_iter().chain([piece.clone()]) {
        (carried.give(item, StackLimits::NONE, &mut stand_ins())).unwrap();
    }
    let order = SmithingOrder {
        steps: vec![Step::Sharpen, Step::Fit],
        work: SmithWork::Finish {
            piece: piece.id,
            draft,
            quench: None,
            copy: None,
            hilt: Hilt::default(),
        },
        bench: None,
        count: 1,
    };
    let checked = carried.check_smithing(&order, &Smithy::default(), &Skills::default());
    checked.map(|_| ())
}

#[test]
fn a_blank_is_finished_only_into_what_it_holds_the_metal_for() {
    let piece = blank(&sword(Size::Small), Material::Iron);
    assert_eq!(finish(&piece, sword(Size::Small)), Ok(()));
    let larger = finish(&piece, sword(Size::Large));
    let too_small = OrderRefused::Smith(SmithRefused::BlankTooSmall);
    assert_eq!(larger, Err(too_small));
    let large = blank(&sword(Size::Large), Material::Iron);
    assert_eq!(finish(&large, sword(Size::Small)), Ok(()));
}

#[test]
fn every_blade_is_finished_from_the_blank_weighed_for_it() {
    for kind in [ItemKind::Dagger, ItemKind::Sword, ItemKind::Longsword] {
        for size in [Size::Small, Size::Medium, Size::Large] {
            let draft = Draft::new(kind, Some(size), RollRequest::NONE);
            let piece = blank(&draft, Material::Bronze);
            assert_eq!(finish(&piece, draft), Ok(()), "{kind:?} {size:?}");
        }
    }
}

#[test]
fn a_weld_needs_a_quarter_of_the_stronger_metal() {
    let weld = |iron, steel| {
        let (iron, steel) = (
            ingot(Material::Iron, iron, None),
            ingot(Material::Steel, steel, None),
        );
        check_weld(&iron, &steel, &[Step::Weld], 1)
    };
    assert_eq!(weld(750, 250), Ok(()));
    assert_eq!(weld(751, 249), Err(SmithRefused::TooLittleStronger));
    // The weaker's share is never understated.
    let (_, pattern) = welded((Material::Iron, 667), (Material::Steel, 333), 1);
    assert_eq!(pattern.with_percent, 67);
}

#[test]
fn a_pattern_is_worth_both_its_metals() {
    let half = Pattern {
        with: Material::Iron,
        with_percent: 50,
        folds: 1,
    };
    let mean = (per_kg(Material::Gold) + per_kg(Material::Iron)) / 2;
    assert_eq!(half.per_kg(Material::Gold), mean);
    let patterned_ingot = ingot(Material::Steel, 2000, Some(half));
    let mut piece = blank(&sword(Size::Medium), Material::Steel);
    let plain = each(&piece);
    patterned(&mut piece, &patterned_ingot);
    assert!(each(&piece) < plain, "half of it is iron");
    let made = completed(
        &piece,
        &sword(Size::Medium),
        &[Step::Sharpen, Step::Fit],
        None::<&Quench>,
        Quality::Common,
        CreatureKind::Human,
        (Id::for_test(9), None),
        &mut stand_ins(),
    )
    .unwrap();
    assert_eq!(made.pattern, Some(half));
    let unpatterned = Item {
        pattern: None,
        ..made.clone()
    };
    assert!(each(&made) < each(&unpatterned));
    assert!(matches!(made.form, Some(ItemForm::Blade(_))));
}

#[test]
fn a_patterned_ingot_is_no_pure_metal() {
    let pattern = Pattern {
        with: Material::Iron,
        with_percent: 50,
        folds: 1,
    };
    let gold = ingot(Material::Gold, 1000, Some(pattern));
    assert_eq!(plain_ingot(&gold), Err(SmithRefused::NotIngot));
    assert!(!crate::tailoring::is_gold(&gold));
    assert!(crate::tailoring::is_gold(&ingot(
        Material::Gold,
        1000,
        None
    )));
    let lead = ingot(Material::Lead, 1000, Some(pattern));
    assert_eq!(crate::glassblowing::Flux::of(&lead), None);
}
