//! Raw goods: what was gathered, picked or split rather than made, worth its
//! weight at a price by how common it is, with no labour. First guesses,
//! anchored on the apple: an Uncommon 200 g fruit is ½ copper before quality,
//! so 1 copper at Common.

use super::per_kg;
use crate::butchery::Piece;
use crate::fruit::{self, Fruits};
use crate::fungus::Fungi;
use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;
use crate::vegetable::{self, Vegetables};

/// A kilogram of herbs: rarer herbs are better quality, which raises them.
const HERB_PER_KG: u64 = 30_000;
const EGG_PER_KG: u64 = 4_000;
const FLOUR_PER_KG: u64 = 2_000;
const ASH_PER_KG: u64 = 200;
/// Tanning's raw goods (leatherwork plan PR 3): bark stripped and ground,
/// alum mined and boiled down, so dearer.
const TANBARK_PER_KG: u64 = 1_000;
const ALUM_PER_KG: u64 = 20_000;
/// Alunite dug and broken (tailoring plan PR 1): cheaper than the alum boiled
/// from it.
const ALUM_STONE_PER_KG: u64 = 2_000;
/// River stones picked up for a sling, and fired clay shot and pellets.
const STONE_PER_KG: u64 = 200;
const CLAY_PER_KG: u64 = 2_000;
/// Glass and pottery's raw goods (glass and pottery plan PR 1): sand dug
/// and washed, soda from natron or ash, lime burnt, grog crushed.
const SAND_PER_KG: u64 = 300;
const SODA_PER_KG: u64 = 3_000;
const LIME_PER_KG: u64 = 800;
const GROG_PER_KG: u64 = 500;
/// What anything gathered is if its table doesn't know it.
const UNKNOWN_PER_KG: u64 = 1_500;

/// What one raw item is worth in fine units before quality, or `None` if it
/// is made, not raw.
pub(super) fn of(item: &Item) -> Option<u64> {
    let (grams, per_kg) = match (item.kind, item.form.as_ref()) {
        (ItemKind::Herb, Some(ItemForm::Herb(form))) => (form.grams, HERB_PER_KG),
        (ItemKind::Herb, _) => (10, HERB_PER_KG),
        (ItemKind::Fruit, Some(ItemForm::Fruit(form))) => {
            let def = Fruits::built_in().get(&form.fruit);
            (
                form.grams,
                def.map_or(UNKNOWN_PER_KG, |def| fruit_per_kg(def.abundance)),
            )
        }
        (ItemKind::Vegetable, Some(ItemForm::Vegetable(form))) => {
            let def = Vegetables::built_in().get(&form.vegetable);
            (
                form.grams,
                def.map_or(UNKNOWN_PER_KG, |def| vegetable_per_kg(def.abundance)),
            )
        }
        (ItemKind::Fungus, Some(ItemForm::Fungus(form))) => {
            let def = Fungi::built_in().get(&form.fungus);
            (
                form.grams,
                def.map_or(UNKNOWN_PER_KG, |def| vegetable_per_kg(def.abundance)),
            )
        }
        (ItemKind::Egg, Some(ItemForm::Egg(form))) => (form.grams, EGG_PER_KG),
        (ItemKind::Flour, Some(ItemForm::Flour(form))) => (form.grams, FLOUR_PER_KG),
        (ItemKind::Log, Some(ItemForm::Log(form))) => (item.own_weight(), per_kg(form.wood)),
        (ItemKind::Kindling, Some(ItemForm::Kindling(form))) => {
            (item.own_weight(), per_kg(form.wood))
        }
        (ItemKind::Ash, _) => (item.own_weight(), ASH_PER_KG),
        (ItemKind::Tanbark, _) => (item.own_weight(), TANBARK_PER_KG),
        (ItemKind::Alum, _) => (item.own_weight(), ALUM_PER_KG),
        // Tailoring's raw goods (tailoring plan PR 1): fibre by its own price
        // (`fibre::Fibre::per_kg`), dyestuffs by theirs.
        (ItemKind::AlumStone, _) => (item.own_weight(), ALUM_STONE_PER_KG),
        (ItemKind::Dyestuff, Some(ItemForm::Dyestuff(form))) => {
            (form.grams(), form.dyestuff.per_kg())
        }
        // Glass and pottery's raw goods, colourants and glazes by their own
        // prices (`shared::glass`, `shared::clay`).
        (ItemKind::Sand, _) => (item.own_weight(), SAND_PER_KG),
        (ItemKind::Soda, _) => (item.own_weight(), SODA_PER_KG),
        (ItemKind::Lime, _) => (item.own_weight(), LIME_PER_KG),
        (ItemKind::Grog, _) => (item.own_weight(), GROG_PER_KG),
        (ItemKind::Colourant, Some(ItemForm::Colourant(form))) => {
            (form.grams(), form.colourant.per_kg())
        }
        (ItemKind::Glaze, Some(ItemForm::Glaze(form))) => (form.grams(), form.glaze.per_kg()),
        (ItemKind::Fibre, Some(ItemForm::Stock(form))) => (
            form.grams,
            form.fibre().map_or(UNKNOWN_PER_KG, |fibre| fibre.per_kg()),
        ),
        // Stones and clay are gathered, worth their weight; the rest is made.
        (_, Some(ItemForm::Ammo(form))) => match form.make.ammo {
            crate::ranged::Ammo::SlingStone => (form.grams(), STONE_PER_KG),
            crate::ranged::Ammo::ClayShot | crate::ranged::Ammo::ClayPellet => {
                (form.grams(), CLAY_PER_KG)
            }
            _ => return None,
        },
        (ItemKind::Meat | ItemKind::AnimalPart, Some(ItemForm::Butchered(form))) => {
            (form.grams, butchered_per_kg(&form.piece))
        }
        (
            ItemKind::Fruit
            | ItemKind::Vegetable
            | ItemKind::Fungus
            | ItemKind::Egg
            | ItemKind::Flour
            | ItemKind::Log
            | ItemKind::Kindling
            | ItemKind::Meat
            | ItemKind::AnimalPart,
            _,
        ) => (item.own_weight(), UNKNOWN_PER_KG),
        _ => return None,
    };
    Some(grams as u64 * per_kg / 1000)
}

fn fruit_per_kg(abundance: fruit::Abundance) -> u64 {
    match abundance {
        fruit::Abundance::Common => 1_500,
        fruit::Abundance::OrchardOnly => 2_000,
        fruit::Abundance::Uncommon => 2_500,
        fruit::Abundance::Rare => 6_000,
    }
}

/// Vegetables', pulses', grains' and fungi's.
fn vegetable_per_kg(abundance: vegetable::Abundance) -> u64 {
    match abundance {
        vegetable::Abundance::Common => 1_500,
        vegetable::Abundance::Uncommon => 2_500,
        vegetable::Abundance::Rare => 6_000,
        vegetable::Abundance::VeryRare => 15_000,
    }
}

/// Parts taken from corpses (`shared::butchery`), first guesses: meat a
/// little dearer than fruit, organs dearer still, the rare stones worth a
/// fortune for their few grams.
fn butchered_per_kg(piece: &Piece) -> u64 {
    match piece {
        Piece::Meat => 3_000,
        Piece::Hide => 2_000,
        Piece::Organ(key) if matches!(key.as_str(), "gallstone" | "bezoar" | "os_cordis") => {
            5_000_000
        }
        Piece::Organ(_) => 4_000,
        Piece::Fat(_) => 2_500,
        Piece::Other(key) if matches!(key.as_str(), "fangs" | "antlers" | "tusks" | "horn") => {
            3_000
        }
        Piece::Other(_) => 1_000,
    }
}
