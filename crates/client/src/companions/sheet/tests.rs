use shared::companion::CompanionSheet;

use super::markup::{COLUMNS, SHEET};
use super::read::gear_of;

#[test]
fn the_panel_is_good_markup() {
    SHEET.assert_good();
}

#[test]
fn the_grids_have_the_columns_drawn() {
    let columns = format!("columns=\"{COLUMNS}\"");
    assert_eq!(SHEET.source.matches(&columns).count(), 2);
}

#[test]
fn a_pet_carries_nothing() {
    let sheet = CompanionSheet {
        who: shared::id::Id::stand_in(1),
        creature: shared::creature::CreatureKind::Human,
        gender: shared::gender::Gender::Neutral,
        quality: shared::item::Quality::Common,
        attributes: None,
        vitals: None,
        gear: None,
        skills: None,
        spellbook: None,
        editable: false,
    };
    assert_eq!(gear_of(&sheet), (Vec::new(), Vec::new()));
}
