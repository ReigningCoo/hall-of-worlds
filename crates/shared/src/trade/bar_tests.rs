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

/// A trade at the bar with `trading` skill, for `gold` copper carried.
fn at_the_bar(
    trade: &ShopTrade,
    stock: &[crate::item::Item],
    carried: &crate::item::Inventory,
) -> Result<Completed, Refusal> {
    let mut ids = 5000u128;
    let mut new_id = || {
        ids += 1;
        crate::id::Id::for_test(ids)
    };
    let limits = crate::item::StackLimits::default();
    let rates = (
        Rates::for_shop(crate::quest::Standing::Stranger, 0),
        BAR_SHOP,
    );
    complete(trade, stock, carried, rates, 100, limits, None, &mut new_id)
}

fn with_coins() -> crate::item::Inventory {
    let mut carried = crate::item::Inventory::default();
    let mut new_id = crate::id::stand_ins();
    let limits = crate::item::StackLimits::default();
    (carried.receive_coins(10_000, limits, None, &mut new_id)).unwrap();
    carried
}

#[test]
fn a_tankard_bought_comes_back_empty_for_its_deposit_alone() {
    let stock = menu();
    let bar = ShopTrade {
        bar: true,
        ..ShopTrade::new(crate::id::Id::for_test(99))
    };
    let mut buying = bar.clone();
    buying.buy(stock[0].id, None, &stock).unwrap();
    let bought = at_the_bar(&buying, &stock, &with_coins()).unwrap();
    let tankard = bought.inventory.find(stock[0].id).unwrap().clone();
    let deposit = i64::from(tankard.inn.deposit.expect("a deposit"));
    assert!(deposit > 0 && deposit < bought.paid);
    let mut selling = bar.clone();
    selling.selling.push(Share {
        item: tankard.id,
        count: 1,
    });
    let full = at_the_bar(&selling, &[], &bought.inventory);
    assert!(matches!(full, Err(Refusal::NotForSale)), "still full");
    let mut carried = bought.inventory.clone();
    carried.replace_carried(crate::cooking::drawn(&tankard, u32::MAX));
    // Not a copper more by haggling.
    selling.paying = Some(-deposit - 1);
    let haggled = at_the_bar(&selling, &[], &carried);
    assert!(matches!(haggled, Err(Refusal::TooShort)));
    selling.paying = None;
    let sold = at_the_bar(&selling, &[], &carried).unwrap();
    assert_eq!(sold.paid, -deposit);
    assert_eq!(sold.stock[0].inn.deposit, None);
}

#[test]
fn a_haggle_lowers_the_deposit_and_a_tip_does_not_raise_it() {
    let stock = menu();
    let rates = Rates::for_shop(crate::quest::Standing::Stranger, 0);
    let full = bar::deposit_of(&stock[0], rates, (100, 100)).unwrap();
    let less = bar::deposit_of(&stock[0], rates, (95, 100)).unwrap();
    assert!(less < full && less >= full * 9 / 10);
    let tipped = bar::deposit_of(&stock[0], rates, (120, 100));
    assert_eq!(tipped, Some(full));
}

#[test]
fn the_inns_own_things_are_neither_sold_nor_traded() {
    let mut item = menu().remove(0);
    assert!(for_sale(&item) && for_trade(&item));
    item.inn.drink = true;
    assert!(!for_sale(&item) && !for_trade(&item));
}
