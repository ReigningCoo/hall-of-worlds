//! What a shop's bottles hold: Herbalists and Potion Shops sell waters (never
//! Salt Water or Rain Water) and oils (brewing plan, owner, 2026-11-17),
//! Herbalists milk and honey too (cooking plan PR 3); which vessels a shop
//! makes (drinks plan PR 2).

use crate::item::ItemKind;
use crate::item_form::RollRequest;
use crate::potion::{LiquidKind, Oil, Water};
use crate::rng::Seed;
use crate::site::BuildingKind;

/// The liquids in the bottles a kind of building sells, each as likely.
const BREWERS: &[LiquidKind] = &[
    LiquidKind::Water(Water::Plain),
    LiquidKind::Water(Water::Cave),
    LiquidKind::Water(Water::Moon),
    LiquidKind::Oil(Oil::Neutral),
    LiquidKind::Oil(Oil::Grain),
    LiquidKind::Oil(Oil::Nut),
    LiquidKind::Oil(Oil::Seed),
];

/// A herbalist's: the brewers' and, until towns have farm shops or general
/// stores, milk and honey (the animal suited to the town by the server).
const HERBALISTS: &[LiquidKind] = &[
    LiquidKind::Water(Water::Plain),
    LiquidKind::Water(Water::Cave),
    LiquidKind::Water(Water::Moon),
    LiquidKind::Oil(Oil::Neutral),
    LiquidKind::Oil(Oil::Grain),
    LiquidKind::Oil(Oil::Nut),
    LiquidKind::Oil(Oil::Seed),
    LiquidKind::Milk,
    LiquidKind::Honey,
    // For scribing spell scrolls (`shared::spell_scroll`).
    LiquidKind::Ink,
];

/// The liquids a kind of building's bottles hold: none if it sells no bottles.
pub fn bottled(kind: BuildingKind) -> &'static [LiquidKind] {
    match kind {
        BuildingKind::Herbalist => HERBALISTS,
        BuildingKind::PotionShop => BREWERS,
        _ => &[],
    }
}

/// What a new item of `item`'s kind in this shop's stock is asked to be, from
/// its own seed: a jeweller's ingot silver or gold, half a gem cutter's gems
/// rough (`jewellers.rs`); a bottle holds one of `bottled`'s liquids; a vessel is one
/// the shop makes, empty (`vessel::vessel_for_shop`); anything else is rolled
/// as usual.
pub fn stock_request(shop: BuildingKind, item: ItemKind, seed: Seed) -> RollRequest {
    // A jeweller's silver and gold, a gem cutter's rough gems.
    if let Some(request) = super::jewellers::jewellery_request(shop, item, seed) {
        return request;
    }
    // A blacksmith's and a leatherworker's traps (`traps.rs`).
    if let Some(request) = super::traps::trap_request(shop, item, seed) {
        return request;
    }
    // A potter's and a glassworks' wares and vessels (`workshops.rs`).
    if let Some(request) = super::workshops::workshop_request(shop, item, seed) {
        return request;
    }
    // A herbalist's leather is Parchment, for spell scrolls.
    if shop == BuildingKind::Herbalist && item == ItemKind::Leather {
        return RollRequest {
            material: Some(crate::material::Material::Parchment),
            ..RollRequest::NONE
        };
    }
    // Stock of what a town's shop keeps (`stock::shop_material`).
    if let Some(stock) = crate::stock::Stock::of(item) {
        return RollRequest {
            material: Some(crate::stock::shop_material(stock, seed)),
            ..RollRequest::NONE
        };
    }
    let vessels = crate::vessel::vessel_for_shop(shop);
    if item == ItemKind::Vessel && !vessels.is_empty() {
        let mut rng = seed.derive("shop vessel").rng();
        let at = rng.range_u64(0, vessels.len() as u64) as usize;
        return RollRequest {
            vessel: Some(vessels[at]),
            // Carpenters' of a wood (`vessel::vessel_material_for_shop`).
            material: crate::vessel::vessel_material_for_shop(shop, seed)
                .filter(|material| vessels[at].takes(*material)),
            ..RollRequest::NONE
        };
    }
    let liquids = bottled(shop);
    if item != ItemKind::Bottle || liquids.is_empty() {
        return RollRequest::NONE;
    }
    let mut rng = seed.derive("shop liquid").rng();
    let at = rng.range_u64(0, liquids.len() as u64) as usize;
    RollRequest {
        liquid: Some(liquids[at]),
        ..RollRequest::NONE
    }
}
