//! What an item is worth, one of it and a whole stack.

use super::{BASE_MINUTES, FINE_PER_COPPER, LABOUR_PER_MINUTE, liquid, per_kg, quality_times, raw};
use crate::bonus::armour_material;
use crate::item::{Item, ItemCategory, ItemKind, Quality};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::potion::{EMPTY_GRAMS, Liquid, Oil};
use crate::pour::BOTTLE_ML;

/// A kilogram of food made from something (dishes, bread), when nothing
/// says what it is made of.
const FOOD_PER_KG: u64 = 3_000;

/// What one of `item` is worth in fine units: its top alone, if a stack, with
/// what is in it, set in it or poured in it. Quest items and spoiled things
/// are worth nothing, and coins what they say.
pub fn each(item: &Item) -> u64 {
    // Quest items, and what has spoiled (durability plan PR 2).
    if item.is_quest_item() || item.kind == crate::item::ItemKind::Spoiled {
        return 0;
    }
    if let Some(copper) = item.kind.coin_value() {
        return copper * FINE_PER_COPPER;
    }
    // A pet for sale, by its animal (companions plan PR 7).
    if let Some(pet) = item.pet() {
        return crate::pet::fine(&pet.animal);
    }
    // A bottle is worth its own quality, whatever is in it (owner, 2026-12-24).
    let bottle = item.bottle().map(|bottle| bottle.quality);
    let made = item.quality.unwrap_or_default();
    let times = quality_times(bottle.unwrap_or(made));
    let own = raw::of(item).unwrap_or_else(|| made_worth(item));
    // A broken arrow or deformed bullet: still shot, worth a quarter.
    let own = match item.ammo().is_some_and(|ammo| ammo.make.damaged) {
        true => own / 4,
        false => own,
    };
    let condition = |worth: u64| worth * item.condition.now as u64 / crate::durability::FULL as u64;
    // A potion at its own quality and freshness; any other liquid counts as
    // Common.
    let poured = match poured(item) {
        Some((liquid @ Liquid::Potion(_), ml)) => {
            condition(liquid::of(&liquid, ml) * quality_times(made))
        }
        Some((liquid, ml)) => liquid::of(&liquid, ml) * quality_times(Quality::Common),
        None => 0,
    };
    let inside: u64 = item.contents.iter().map(|placed| total(&placed.item)).sum();
    let gems: u64 = item.set_gems().map(total).sum();
    // Worn or decayed, worth as much less (durability plan PR 1): a bottle
    // itself does neither, only what is in it.
    let own = match bottle {
        Some(_) => own * times,
        None => condition(own * times),
    };
    own + poured + inside + gems
}

/// What a whole stack is worth in fine units: every item in it.
pub fn total(item: &Item) -> u64 {
    let stacked: u64 = item.above.iter().map(total).sum();
    each(item) * item.count as u64 + stacked
}

/// What it is mainly made of: by its form, else its category's usual
/// material (none for food). Also durability's hardness.
pub fn main_material(item: &Item) -> Option<Material> {
    material(item).or_else(|| usual_material(item.kind))
}

/// A made item's materials and labour, before quality.
fn made_worth(item: &Item) -> u64 {
    let def = item.kind.def();
    let grams = own_grams(item) as u64;
    let materials = match main_material(item) {
        Some(material) => grams * metals_per_kg(item, material) / 1000,
        None => grams * FOOD_PER_KG / 1000,
    };
    // Glass by its colour; clay unfired at a quarter of what it fires into
    // (glass and pottery plan PR 1).
    let materials = match item.stock() {
        Some(stock) if let Some(colour) = stock.glass_colour() => {
            materials * colour.value_percent() / 100
        }
        Some(stock) if stock.stock == crate::stock::Stock::Clay => materials / 4,
        _ => materials,
    };
    // The servings of a dish share the time it took to cook.
    let servings = item.food().map_or(1, |food| food.servings.max(1)) as u64;
    let labour = BASE_MINUTES * def.make_percent / 100 * LABOUR_PER_MINUTE / servings;
    // A pattern-welded ingot is worth more (smithing plan PR 2).
    match item
        .stock()
        .and_then(|stock| Some((stock.material, stock.pattern?)))
    {
        Some((metal, pattern)) => (materials + labour) * pattern.value_percent(metal) / 100,
        None => materials + labour,
    }
}

/// What a kilogram of its main `material` is worth: a pattern-welded item's
/// both metals' by their shares.
fn metals_per_kg(item: &Item, material: Material) -> u64 {
    let stock = item.stock().and_then(|stock| stock.pattern);
    let work = item.work().and_then(|work| work.pattern);
    match stock.or(work).or(item.pattern) {
        Some(pattern) => pattern.per_kg(material),
        None => per_kg(material),
    }
}

/// What it weighs itself, without anything in it, set in it or poured in it.
fn own_grams(item: &Item) -> u32 {
    let form = item.form.as_ref();
    let grams = form
        .and_then(|form| form.grams_at(item.made.size))
        .unwrap_or(item.kind.def().weight);
    match form {
        Some(ItemForm::Bottle(_)) => EMPTY_GRAMS,
        // A gram a millilitre of what is in them.
        Some(ItemForm::Cask(cask)) => grams.saturating_sub(cask.ml),
        Some(ItemForm::Vessel(vessel)) => grams.saturating_sub(vessel.ml),
        Some(ItemForm::Lantern(lantern)) => grams.saturating_sub(lantern.ml),
        _ => grams,
    }
}

/// What is poured in it, and how much.
fn poured(item: &Item) -> Option<(Liquid, u32)> {
    match item.form.as_ref()? {
        ItemForm::Bottle(bottle) => Some((bottle.liquid.clone()?, BOTTLE_ML)),
        ItemForm::Cask(cask) => Some((cask.liquid.clone()?, cask.ml)),
        ItemForm::Vessel(vessel) => Some((vessel.liquid.clone()?, vessel.ml)),
        // A lantern doesn't keep which oil: the plainest.
        ItemForm::Lantern(lantern) => Some((Liquid::Oil(Oil::Neutral), lantern.ml)),
        _ => None,
    }
}

/// What its form says it is made of, the main part if several.
fn material(item: &Item) -> Option<Material> {
    if let Some(material) = armour_material(item) {
        return Some(material);
    }
    // Wares, vessels and bottles (`shared::ware`).
    if let Some(material) = item.made_of() {
        return Some(material);
    }
    Some(match item.form.as_ref()? {
        ItemForm::Blade(blade) => blade.blade_metal,
        ItemForm::Blunt(blunt) => blunt.head_material,
        ItemForm::Ranged(ranged) => ranged.main,
        ItemForm::Shield(shield) => shield.main,
        ItemForm::Ammo(ammo) => return ammo.material(),
        ItemForm::Ring(ring) => ring.metal,
        ItemForm::Necklace(necklace) => necklace.metal,
        ItemForm::Gem(gem) => gem.material,
        ItemForm::Footwear(footwear) => footwear.upper,
        ItemForm::Under(under) => under.material,
        ItemForm::Clothing(clothing) => clothing.material,
        ItemForm::Cask(cask) => cask.wood,
        ItemForm::Stock(stock) => stock.material,
        ItemForm::Work(work) => work.material,
        ItemForm::Furniture(furniture) => furniture.wood,
        ItemForm::Part(part) => part.metal(),
        ItemForm::Sheath(sheath) => sheath.leather,
        ItemForm::Lace(lace) => lace.leather,
        _ => return None,
    })
}

/// What a kind is taken to be made of when its form doesn't say: none for
/// food.
fn usual_material(kind: ItemKind) -> Option<Material> {
    Some(match kind.category() {
        ItemCategory::Weapons => Material::Steel,
        ItemCategory::Armour | ItemCategory::Containers => Material::Leather,
        ItemCategory::Clothing => Material::Linen,
        ItemCategory::Jewellery => Material::Silver,
        ItemCategory::Food => return None,
        ItemCategory::Valuables | ItemCategory::Materials => Material::Wood,
        ItemCategory::Other => Material::Iron,
    })
}
