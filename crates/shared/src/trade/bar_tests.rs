use super::*;
use crate::item::ItemKind;
use crate::potion::Liquid;
use crate::value::{FINE_PER_COPPER, total};

fn menu() -> Vec<crate::item::Item> {
    let mut next = 0u128;
    bar_menu(&mut || {
        next += 1;
        crate::id::Id::for_test(next)
    })
}

#[test]
fn the_menu_starts_with_a_tankard_of_ale() {
    let menu = menu();
    assert_eq!(menu.len(), 3);
    let Some(crate::item_form::ItemForm::Vessel(first)) = &menu[0].form else {
        panic!("not a vessel: {:?}", menu[0]);
    };
    assert_eq!(first.vessel, crate::vessel::VesselKind::Tankard);
    assert_eq!(first.ml, first.vessel.most_ml());
    match &first.liquid {
        Some(Liquid::Drink(drink)) => assert_eq!(drink.name(), "Ale"),
        other => panic!("not ale: {other:?}"),
    }
    assert!(menu.iter().all(|item| item.kind == ItemKind::Vessel));
}

/// Mostly the vessel's own worth (the drink is a few copper): what a
/// tankard of ale costs is well within a new character's gold coin.
#[test]
fn every_drink_costs_about_a_silver_at_the_bar() {
    let rates = Rates::for_shop(crate::quest::Standing::Stranger, 0);
    for item in menu() {
        let copper = shop_asks(total(&item), rates).div_ceil(FINE_PER_COPPER);
        assert!((50..=150).contains(&copper), "{copper} copper: {item:?}");
    }
}
