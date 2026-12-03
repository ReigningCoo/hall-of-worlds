//! Rolling a holder: as shops and Give Item make them, of a length it is made
//! in, or one made to fit a weapon.

use super::fit::length;
use super::{Hanger, SheathForm};
use crate::item::{Item, Quality};
use crate::material::{Category, Material};
use crate::rng::Rng;

/// The leathers a holder may be made of, the commonest first.
const LEATHERS: [(Material, u64); 3] = [
    (Material::Leather, 6),
    (Material::HardenedLeather, 3),
    (Material::BuffLeather, 1),
];
/// The woods of a sheath's or scabbard's core: light ones.
const WOODS: [(Material, u64); 3] = [
    (Material::Poplar, 2),
    (Material::Willow, 2),
    (Material::Beech, 1),
];

/// A holder of this kind, its length rolled from those it is made in,
/// leather, wooden or metal-fitted, better made more often fitted, and with
/// any material asked for: a leather, a wood for the core (not a frog's) or a
/// metal for its fittings. `None` when the material can't be.
pub fn roll_sheath(
    rng: &mut Rng,
    hanger: Hanger,
    quality: Quality,
    asked: Option<Material>,
) -> Option<SheathForm> {
    let lengths: Vec<(u16, u64)> = hanger.lengths().map(|length| (length, 1)).collect();
    let length = rng.pick_weighted(&lengths);
    make(rng, hanger, length, quality, asked)
}

/// A holder made to fit this weapon, if any takes it: as long as its blade
/// (or haft), rounded up to the next length it is made in.
pub fn sheath_for(rng: &mut Rng, weapon: &Item, quality: Quality) -> Option<SheathForm> {
    let hanger = Hanger::for_weapon(weapon.kind)?;
    let wanted = length(hanger, weapon)?;
    let length = hanger.lengths().find(|&length| length >= wanted)?;
    let form = make(rng, hanger, length, quality, None)?;
    super::fits(&form, weapon).then_some(form)
}

fn make(
    rng: &mut Rng,
    hanger: Hanger,
    length: u16,
    quality: Quality,
    asked: Option<Material>,
) -> Option<SheathForm> {
    let category = asked.map(Material::category);
    match category {
        None | Some(Category::Leather | Category::Metal) => {}
        Some(Category::Wood) if hanger != Hanger::Frog => {}
        Some(_) => return None,
    }
    let leather = match category {
        Some(Category::Leather) => asked?,
        _ => rng.pick_weighted(&LEATHERS),
    };
    // Fitted with metal more often the better it is made; a core now and then.
    let rank = Quality::ALL.iter().position(|&q| q == quality).unwrap_or(1) as u64;
    let fittings = match category {
        Some(Category::Metal) => asked,
        None if rng.range_u64(0, 6) < rank => Some(rng.pick_weighted(&metals(quality))),
        _ => None,
    };
    let wood = match category {
        Some(Category::Wood) => asked,
        None if hanger != Hanger::Frog && rng.range_u64(0, 4) == 0 => {
            Some(rng.pick_weighted(&WOODS))
        }
        _ => None,
    };
    Some(SheathForm {
        hanger,
        length,
        leather,
        wood,
        fittings,
    })
}

/// Every material one may be asked to be made of: its leathers, a core's
/// woods (not a frog's) and its fittings' metals.
pub fn materials(hanger: Hanger) -> Vec<Material> {
    let woods = WOODS.iter().filter(|_| hanger != Hanger::Frog);
    let metals = metals(Quality::Artifact);
    (LEATHERS.iter().chain(woods).chain(&metals))
        .map(|&(material, _)| material)
        .collect()
}

/// Give Item's options for one (`item_form::choices`): its `materials`.
pub fn sheath_choices(hanger: Hanger) -> crate::item_form::Choices {
    crate::item_form::Choices {
        materials: materials(hanger),
        ..Default::default()
    }
}

/// The metals fittings are of: silver and gold only on fine work.
fn metals(quality: Quality) -> Vec<(Material, u64)> {
    let fine = quality >= Quality::Rare;
    vec![
        (Material::Iron, 4),
        (Material::Steel, 2),
        (Material::Bronze, 3),
        (Material::Brass, 3),
        (Material::Silver, if fine { 2 } else { 0 }),
        (Material::Gold, if quality >= Quality::Epic { 1 } else { 0 }),
    ]
}
