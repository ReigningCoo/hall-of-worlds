//! What an item gives while worn: a pure function of the item (its kind,
//! quality, own weight and material), so both sides always agree.

use super::material::{MaterialFactors, armour_material, material_factors};
use super::quality::quality_bonuses;
use super::stat::PER_CENT;
use super::stat::{Bonus, Stat};
use crate::item::{Item, ItemCategory, Quality};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::sheet::Attribute;
use crate::shield::{SLUNG_AGILITY_PERCENT, SLUNG_MOVE_PERCENT, by_cover};
use crate::underclothes::Garment;
use crate::vitals::Vital;

/// Toughness each kilogram of armour gives, at Common quality (owner, 2026-11-14).
pub const TOUGHNESS_PER_KG: i64 = 10;
/// Agility each kilogram of armour costs (owner, 2026-11-14).
pub const AGILITY_PER_KG: i64 = 2;
/// The most Mana each kilogram of armour costs (owner, 2026-11-14).
pub const MANA_PER_KG: i64 = 1;

/// How much better armour's Toughness is for its quality, in thousandths: Poor
/// 0.75, Common 1, a quarter more a step to Legendary 2, Artifact 2.5 (first
/// guesses). No quality counts as Common.
pub const fn quality_factor(quality: Option<Quality>) -> i64 {
    match quality {
        Some(Quality::Poor) => 750,
        None | Some(Quality::Common) => 1000,
        Some(Quality::Uncommon) => 1250,
        Some(Quality::Rare) => 1500,
        Some(Quality::Epic) => 1750,
        Some(Quality::Legendary) => 2000,
        Some(Quality::Artifact) => 2500,
    }
}

/// Will a hair shirt costs while worn, in thousandths of a percent: a light
/// −5% (owner, 2026-11-14; other, better bonuses may come later).
pub const HAIR_SHIRT_WILL: i32 = -5 * PER_CENT;

/// What this item gives while worn or held: armour by its weight
/// (`armour_bonuses`; not a held shield, which blocks instead), a shield
/// slung on the back slower moves and less Agility (`slung_bonuses`), a hair
/// shirt less Will, then its quality's bonuses (`quality_bonuses`) and a
/// potion's quench (`craft::Quenched`).
pub fn item_bonuses(item: &Item) -> Vec<Bonus> {
    let shield = matches!(item.form, Some(ItemForm::Shield(_)));
    let mut bonuses = if item.kind.category() == ItemCategory::Armour && !shield {
        armour_bonuses(item)
    } else if item.is_slung() {
        slung_bonuses(item)
    } else if is_hair_shirt(item) {
        vec![Bonus::percent(
            Stat::Attribute(Attribute::Will),
            HAIR_SHIRT_WILL,
        )]
    } else {
        Vec::new()
    };
    bonuses.extend(quality_bonuses(item));
    // A potion it was quenched in (`shared::craft`).
    bonuses.extend(item.quenched.and_then(|quenched| quenched.bonus()));
    bonuses
}

/// A shield slung on the back's (shields plan PR 6): moves cost more and
/// Agility is lower by how much of a body it covers (`shield::by_cover`).
fn slung_bonuses(item: &Item) -> Vec<Bonus> {
    let Some(ItemForm::Shield(shield)) = &item.form else {
        return Vec::new();
    };
    let face = shield.face_cm2();
    let share = |most: u32| clamp(by_cover(face, u64::from(most) * PER_CENT as u64) as i64);
    vec![
        Bonus::percent(Stat::MoveCost, share(SLUNG_MOVE_PERCENT)),
        Bonus::percent(
            Stat::Attribute(Attribute::Agility),
            -share(SLUNG_AGILITY_PERCENT),
        ),
    ]
}

/// A shirt of haircloth (not a horsehair petticoat, which is haircloth too).
fn is_hair_shirt(item: &Item) -> bool {
    matches!(
        item.form.as_ref(),
        Some(ItemForm::Under(form))
            if matches!(form.garment, Garment::Shirt(_)) && form.material == Material::Haircloth
    )
}

/// Armour's: by the kilogram of the piece's own weight (without anything in
/// it), Toughness by its quality and material, less Agility and most Mana by
/// its material.
fn armour_bonuses(item: &Item) -> Vec<Bonus> {
    let grams = i64::from(piece_grams(item));
    let material = armour_material(item).map_or(MaterialFactors::USUAL, material_factors);
    // Thousandths of a point per kilogram is one per gram.
    let toughness =
        TOUGHNESS_PER_KG * grams * quality_factor(item.quality) / 1000 * material.toughness / 1000;
    let agility = AGILITY_PER_KG * grams * material.agility / 1000;
    let mana = MANA_PER_KG * grams * material.mana / 1000;
    vec![
        Bonus::flat(Stat::Attribute(Attribute::Toughness), clamp(toughness)),
        Bonus::flat(Stat::Attribute(Attribute::Agility), clamp(-agility)),
        Bonus::flat(Stat::Most(Vital::Mana), clamp(-mana)),
    ]
}

/// The own weight of the armour among `worn`, in grams: what footsteps clank
/// by (`noise::Footsteps`).
pub fn armour_grams(worn: &[Item]) -> u32 {
    (worn.iter())
        .filter(|item| item.kind.category() == ItemCategory::Armour)
        .map(piece_grams)
        .sum()
}

/// One piece's own weight in grams: its form's, or its kind's.
fn piece_grams(item: &Item) -> u32 {
    item.form
        .as_ref()
        .and_then(|form| form.grams_at(item.made.size))
        .unwrap_or(item.kind.def().weight)
}

fn clamp(milli: i64) -> i32 {
    milli.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}
