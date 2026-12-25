//! Garments' own options on a draft's writer (tailoring plan PR 3b-3).

use shared::clothing::GarmentOpt;
use shared::item::ItemKind;
use shared::item_form::RollRequest;

use super::extra_options::{ExtraKey, ExtraValue, extra_asking};
use super::garment_options::{options as extra_options, words};

#[test]
fn names_read_as_words() {
    assert_eq!(words("LacedFront"), "Laced front");
    assert_eq!(words("true"), "Yes");
    assert_eq!(words("Knee"), "Knee");
}

#[test]
fn a_tunic_offers_its_cut_and_stitching_by_tool() {
    let mut request = RollRequest::NONE;
    let options = extra_options(ItemKind::Tunic, &mut request);
    let keys: Vec<ExtraKey> = options.iter().map(|option| option.key).collect();
    assert!(keys.contains(&ExtraKey::Garment(GarmentOpt::Length)));
    assert!(keys.contains(&ExtraKey::Garment(GarmentOpt::Closure)));
    let length = &options[0];
    assert_eq!(length.any, "Any length (Shears)");
    assert!(length.values.len() > 1);
    assert_eq!(length.chosen, None);
    assert!(extra_options(ItemKind::Sword, &mut request).is_empty());
}

#[test]
fn choosing_asks_in_the_tools_field_and_any_lets_go() {
    let mut request = RollRequest::NONE;
    let options = extra_options(ItemKind::Tunic, &mut request);
    let ExtraValue::Garment(length) = options[0].values.last().unwrap().0 else {
        panic!("a garment's option");
    };
    let asked = extra_asking(
        request,
        ExtraKey::Garment(GarmentOpt::Length),
        Some(ExtraValue::Garment(length)),
    );
    assert_eq!(
        asked.tailored.unwrap().get(GarmentOpt::Length),
        Some(length)
    );
    assert_eq!(asked.sewn, None);
    let mut again = asked;
    let shown = extra_options(ItemKind::Tunic, &mut again);
    assert_eq!(shown[0].chosen, Some(ExtraValue::Garment(length)));
    let cleared = extra_asking(asked, ExtraKey::Garment(GarmentOpt::Length), None);
    assert_eq!(cleared.tailored, None);
}

#[test]
fn a_value_no_longer_offered_is_let_go() {
    let mut request = extra_asking(
        RollRequest::NONE,
        ExtraKey::Garment(GarmentOpt::Length),
        Some(ExtraValue::Garment(200)),
    );
    extra_options(ItemKind::Tunic, &mut request);
    assert_eq!(request.tailored, None);
}
