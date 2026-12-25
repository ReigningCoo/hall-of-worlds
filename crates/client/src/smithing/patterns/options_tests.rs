//! Everything the Patterns tab's extra dropdowns offer can be smithed, with
//! every tool, and keeps the option.

use shared::craft::{Draft, WorkHistory, finish_seed};
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::{Field, RollRequest};
use shared::material::Material;
use shared::smithing;
use shared::stock::Stock;

use super::{Patterns, kinds};
use crate::craft_panel::field_tests::{all_offered, drafts, keeps, shown};
use crate::craft_panel::{ExtraKey, extra_asking};

const HUMAN: CreatureKind = CreatureKind::Human;

/// Smithed of `metal`: shaped, then finished by every step its blank may
/// have but hardening, which decides no option.
fn smithed(draft: &Draft, metal: Material) -> Option<Item> {
    let blank = smithing::Blank::for_draft(draft)?;
    let id = Id::for_test(50);
    let grams = smithing::product_grams(draft, metal, finish_seed(id), HUMAN)?;
    let route = blank.route();
    let mut history = WorkHistory::default();
    for tool in (route.shape.iter()).flat_map(|step| step.tools()) {
        history.add_step(*tool, 1, Some(Quality::Common));
    }
    let ranks = (history, Quality::Common, Quality::Common);
    let grams = smithing::blank_grams(blank, grams);
    let piece = smithing::shaped(draft, metal, grams, ranks, id, None);
    let steps: Vec<smithing::Step> = (route.finish.iter().chain(route.finish_may))
        .copied()
        .filter(|&step| step != smithing::Step::Harden)
        .collect();
    smithing::check_finishing(blank, metal, &steps, None).ok()?;
    let ids = (Id::for_test(60), None);
    let new_id = &mut stand_ins();
    smithing::completed(
        &piece,
        draft,
        &steps,
        None,
        Quality::Common,
        HUMAN,
        ids,
        new_id,
    )
    .ok()
}

#[test]
fn every_option_patterns_offer_can_be_smithed() {
    let patterns = Patterns::default();
    let drafts = drafts(&patterns.writer, &kinds());
    for (draft, field) in &drafts {
        let tools: Vec<ItemKind> = (smithing::Step::ALL.iter())
            .flat_map(|step| step.tools().iter().copied())
            .collect();
        let kept = smithing::request_for(draft, &tools);
        keeps(draft, *field, &kept);
        let made = Stock::Ingot
            .materials()
            .into_iter()
            .find_map(|metal| smithed(draft, metal));
        assert!(made.is_some(), "{draft:?}");
    }
    all_offered(
        &drafts,
        &[
            Field::Trap,
            Field::Part,
            Field::Links,
            Field::Weave,
            Field::Rings,
            Field::Sleeves,
            Field::ScaleShape,
            Field::PlateSize,
        ],
    );
}

#[test]
fn a_torsos_own_options_wait_for_its_construction() {
    use shared::armour::Construction;
    let patterns = Patterns::default();
    let kind = ItemKind::TorsoArmour;
    let mut request = RollRequest::NONE;
    assert!(shown(&patterns.writer, kind, &mut request).is_empty());
    request.construction = Some(Construction::Mail);
    let options = shown(&patterns.writer, kind, &mut request);
    let links = &options[0];
    assert_eq!(links.key, ExtraKey::Field(Field::Links));
    assert_eq!(links.any, "Any links (Mail Pliers)");
    // Asked, then the construction let go of: its links go with it.
    let mut request = extra_asking(request, links.key, Some(links.values[0].0));
    assert!(request.links.is_some());
    request.construction = None;
    shown(&patterns.writer, kind, &mut request);
    assert_eq!(request, RollRequest::NONE);
}
