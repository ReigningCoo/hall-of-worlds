//! Rolling a shield: a design of the family by weight, then its height and
//! width from its grid, then each property in turn within what its row
//! allows. The order of the rolls is fixed: changing it changes every shield
//! rolled. Only sizes and makes that go together are offered, so nothing is
//! rolled and thrown away.

use super::grid::STEP_CM;
use super::table::{Row, row, rows};
use super::{Boss, Construction, Design, Family, Paint, ShieldForm};
use crate::creature::Size;
use crate::material::Material;
use crate::rng::Rng;

/// How often each family is rolled when any shield is asked for.
pub(super) const FAMILIES: [(Family, u64); 4] = [
    (Family::Buckler, 20),
    (Family::Round, 40),
    (Family::Kite, 25),
    (Family::Tower, 15),
];

/// Any shield, its family rolled first, its face's main part of `material`
/// if asked (`None` if nothing is made of it).
pub fn roll_any_shield(
    rng: &mut Rng,
    size: Size,
    material: Option<Material>,
) -> Option<ShieldForm> {
    let families: Vec<(Family, u64)> = FAMILIES
        .into_iter()
        .filter(|&(family, _)| material.is_none_or(|wanted| family_made_of(family, wanted)))
        .collect();
    if families.is_empty() {
        return None;
    }
    let family = rng.pick_weighted(&families);
    roll_shield(rng, family, size, material)
}

/// A shield of this family made at `size`, its face's main part of
/// `material` if asked (`None` if no design of the family is made of it).
/// One made at another size than ordinary is called by its generic name.
pub fn roll_shield(
    rng: &mut Rng,
    family: Family,
    size: Size,
    material: Option<Material>,
) -> Option<ShieldForm> {
    let designs: Vec<(Design, u64)> = rows()
        .filter(|row| row.family == family && row.weight > 0)
        .filter(|row| material.is_none_or(|wanted| !heights(row, Some(wanted)).is_empty()))
        .map(|row| (row.design, row.weight))
        .collect();
    if designs.is_empty() {
        return None;
    }
    let design = rng.pick_weighted(&designs);
    roll_design(rng, design, size, material)
}

/// One of this design, as `roll_shield` makes it once chosen: `None` if it
/// isn't made of `material`.
pub fn roll_design(
    rng: &mut Rng,
    design: Design,
    size: Size,
    material: Option<Material>,
) -> Option<ShieldForm> {
    let row = row(design);
    let heights = heights(row, material);
    let &height = heights.get(rng.range_u64(0, heights.len().max(1) as u64) as usize)?;
    let widths = row.width.at(height);
    let width = widths[rng.range_u64(0, widths.len() as u64) as usize];
    let constructions = constructions(row, height, material);
    let construction = rng.pick_weighted(&constructions);
    let main = match material {
        Some(wanted) => wanted,
        None => rng.pick_weighted(&mains(row, construction)),
    };
    let facing = rng.pick_weighted(&among(row.facings, construction.facings()));
    let rim = rng.pick_weighted(&among(row.rims, construction.rims()));
    let boss = rng.pick_weighted(&bosses(row, construction));
    let grip = rng.pick_weighted(row.grips);
    let guige = rng.range_u64(0, 100) < row.guige;
    let profile = rng.pick_weighted(row.profiles);
    let paint = Paint::roll(rng, row.patterns);
    Some(ShieldForm {
        design,
        height,
        width,
        construction,
        main,
        facing,
        rim,
        boss,
        grip,
        guige,
        profile,
        extras: row.extras,
        darts: row.hollow,
        paint,
        generic_only: size != Size::Medium,
        slung: false,
        placed: None,
    })
}

/// The heights a row is made at (in steps of 5 cm) with some construction
/// that can be that tall, and made of `material` if asked.
fn heights(row: &Row, material: Option<Material>) -> Vec<u16> {
    let (least, most) = row.height;
    (least..=most)
        .step_by(usize::from(STEP_CM))
        .filter(|&height| !constructions(row, height, material).is_empty())
        .collect()
}

/// A row's constructions that can be this tall, and made of `material`.
fn constructions(row: &Row, height: u16, material: Option<Material>) -> Vec<(Construction, u64)> {
    (row.constructions.iter().copied())
        .filter(|&(construction, _)| height <= construction.most_cm())
        .filter(|&(construction, _)| {
            material.is_none_or(|wanted| {
                mains(row, construction)
                    .iter()
                    .any(|&(main, _)| main == wanted)
            })
        })
        .collect()
}

/// What a row's main part may be made of in this construction: its own list,
/// as far as the construction takes them, else the construction's.
pub(super) fn mains(row: &Row, construction: Construction) -> Vec<(Material, u64)> {
    let own: Vec<_> = (row.mains.iter().copied())
        .filter(|&(material, _)| construction.takes(material))
        .collect();
    match own.is_empty() {
        true => construction.mains().to_vec(),
        false => own,
    }
}

/// A row's own options, as far as the construction allows them, else the
/// construction's.
fn among<T: Copy + PartialEq>(own: &[(T, u64)], allowed: &[(T, u64)]) -> Vec<(T, u64)> {
    let kept: Vec<_> = (own.iter().copied())
        .filter(|(option, _)| allowed.iter().any(|(other, _)| other == option))
        .collect();
    match kept.is_empty() {
        true => allowed.to_vec(),
        false => kept,
    }
}

/// A row's bosses this construction takes: a domed one in place of a spiked
/// one where it can't take a spike.
fn bosses(row: &Row, construction: Construction) -> Vec<(Boss, u64)> {
    (row.bosses.iter())
        .map(|&(boss, weight)| match boss {
            Boss::Spiked if !construction.takes_spike() => (Boss::Domed, weight),
            _ => (boss, weight),
        })
        .collect()
}

/// Whether any design of the family can be made of this.
fn family_made_of(family: Family, material: Material) -> bool {
    rows()
        .filter(|row| row.family == family && row.weight > 0)
        .any(|row| !heights(row, Some(material)).is_empty())
}

/// Every material a shield's face may be made of, for Give Item.
pub fn main_materials() -> Vec<Material> {
    let mut materials: Vec<Material> = rows()
        .filter(|row| row.weight > 0)
        .flat_map(|row| {
            (row.constructions.iter()).flat_map(|&(construction, _)| mains(row, construction))
        })
        .map(|(material, _)| material)
        .collect();
    materials.sort();
    materials.dedup();
    materials
}
