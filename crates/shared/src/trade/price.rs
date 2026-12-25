//! What a shop pays for one thing and asks for one, in fine units (a
//! thousandth of a copper, `shared::value`), from its value and the rates.

use super::Rates;
use crate::item::{Item, ItemKind};
use crate::shop::sells;
use crate::site::BuildingKind;
use crate::value::{each, total};

/// What a shop pays for something it doesn't normally sell, as a share of
/// what it would pay otherwise: after everything else (owner).
pub const NOT_SOLD_PERCENT: u64 = 50;

/// What a shop pays for something worth `value` (fine units).
pub fn shop_pays(value: u64, rates: Rates, normally_sold: bool) -> u64 {
    let pays = value * u64::from(rates.buys) / 100;
    match normally_sold {
        true => pays,
        false => pays * NOT_SOLD_PERCENT / 100,
    }
}

/// What a shop of this kind pays for `item`, a whole stack of it if one, and
/// all it holds: each thing by its own kind, whatever it lies in.
pub fn shop_pays_for(item: &Item, rates: Rates, shop: BuildingKind) -> u64 {
    let held = || item.contents.iter().map(|placed| &placed.item);
    let inside: u64 = held().map(total).sum();
    let own = each(item).saturating_sub(inside) * u64::from(item.count);
    let paid = shop_pays(own, rates, normally_sold(shop, item.kind));
    let rest = held().chain(&item.above);
    paid + rest
        .map(|item| shop_pays_for(item, rates, shop))
        .sum::<u64>()
}

/// What a shop asks for something worth `value` (fine units): the same
/// whether or not it was bought in, as it resells at its normal price.
pub fn shop_asks(value: u64, rates: Rates) -> u64 {
    value * u64::from(rates.sells) / 100
}

/// Whether a shop of this kind normally sells things of this kind.
pub fn normally_sold(shop: BuildingKind, kind: ItemKind) -> bool {
    sells(shop).iter().any(|&(sold, _)| sold == kind)
}
