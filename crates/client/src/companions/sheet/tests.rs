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

/// Everything that can grow long scrolls within a share of the window.
#[test]
fn every_page_fits_the_window() {
    for id in ["attributes", "grids", "skills", "spells"] {
        let scroll = format!("<scroll id=\"{id}_scroll\" max-height=\"50%\">");
        assert!(SHEET.source.contains(&scroll), "{id}");
    }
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

#[test]
fn a_pets_pack_is_what_its_tack_holds() {
    use shared::creature::CreatureKind;
    use shared::item::{Inventory, Item, ItemKind, Made, StackLimits};
    let horse = CreatureKind::Horse;
    let mut gear = Inventory {
        creature: horse,
        size: (0, 0),
        ..Inventory::default()
    };
    let saddle = Item {
        made: Made::for_body(ItemKind::Saddle, horse.def().size, None, false),
        ..Item::new(shared::id::Id::stand_in(1), ItemKind::Saddle)
    };
    gear.wear_new(saddle).expect("a saddle");
    let rivets = Item::new(shared::id::Id::stand_in(2), ItemKind::Rivets);
    (gear.give(rivets, StackLimits::NONE, &mut shared::id::stand_ins())).expect("room");
    let sheet = CompanionSheet {
        who: shared::id::Id::stand_in(9),
        creature: horse,
        gender: shared::gender::Gender::Neutral,
        quality: shared::item::Quality::Common,
        attributes: None,
        vitals: None,
        gear: Some(gear),
        skills: None,
        spellbook: None,
        editable: false,
    };
    let (worn, pack) = gear_of(&sheet);
    assert_eq!(worn.len(), 1);
    assert_eq!(pack.len(), 1);
    assert_eq!(pack[0].kind, ItemKind::Rivets);
}
