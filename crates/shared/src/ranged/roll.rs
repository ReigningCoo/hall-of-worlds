//! Rolling a ranged weapon: a design of the family by weight, then each
//! property in turn within what its row allows. The order of the rolls is
//! fixed: changing it changes every weapon rolled.

use super::table::{Row, row, rows};
use super::{Design, Family, RangedForm, Spanning};
use crate::creature::Size;
use crate::material::Material;
use crate::rng::Rng;

/// An ordinary weapon of this family made at `size`, its main part of
/// `material` if asked (`None` if no design of the family is made of it).
/// One made at another size than ordinary is called by its generic name.
pub fn roll_ranged(
    rng: &mut Rng,
    family: Family,
    size: Size,
    material: Option<Material>,
) -> Option<RangedForm> {
    let designs: Vec<(Design, u64)> = rows()
        .filter(|row| row.family == family && row.weight > 0)
        .filter(|row| material.is_none_or(|wanted| made_of(row, wanted)))
        .map(|row| (row.design, row.weight))
        .collect();
    if designs.is_empty() {
        return None;
    }
    let design = rng.pick_weighted(&designs);
    roll_design(rng, design, size, material)
}

/// One of this design, as `roll_ranged` makes it once chosen: `None` if it
/// isn't made of `material`.
pub fn roll_design(
    rng: &mut Rng,
    design: Design,
    size: Size,
    material: Option<Material>,
) -> Option<RangedForm> {
    let row = row(design);
    if material.is_some_and(|wanted| !made_of(row, wanted)) {
        return None;
    }
    let (short, long) = row.length;
    let length = rng.range_u64(u64::from(short), u64::from(long) + 1) as u16;
    let main = match material {
        Some(wanted) => {
            // Rolled anyway, so asking leaves the rolls after it as they were.
            pick(rng, row.mains);
            Some(wanted)
        }
        None => pick(rng, row.mains),
    };
    let second = pick(rng, row.seconds);
    let profile = pick(rng, row.profiles);
    let spanning = pick(rng, row.spannings);
    let draw = roll_draw(rng, row, spanning, length);
    let count = match row.count {
        (0, 0) => 0,
        (least, most) => roll_count(rng, least, most),
    };
    Some(RangedForm {
        design,
        length,
        draw,
        main: main.expect("every row has a main material"),
        second,
        profile,
        spanning,
        count,
        generic_only: size != Size::Medium,
    })
}

/// Whether its main part can be made of this.
fn made_of(row: &Row, material: Material) -> bool {
    row.mains
        .iter()
        .any(|&(main, weight)| main == material && weight > 0)
}

fn pick<T: Copy>(rng: &mut Rng, options: &[(T, u64)]) -> Option<T> {
    (!options.is_empty()).then(|| rng.pick_weighted(options))
}

/// Its draw from its make: within its row's span (or its spanning's), half by
/// how long it is for its design, half by chance. 0 for what doesn't draw.
fn roll_draw(rng: &mut Rng, row: &Row, spanning: Option<Spanning>, length: u16) -> u16 {
    if !row.family.draws() {
        return 0;
    }
    let (least, most) = match (row.draw, spanning) {
        ((0, 0), Some(spanning)) => spanning.draw(),
        (draw, _) => draw,
    };
    let (short, long) = row.length;
    let span = u64::from(long.saturating_sub(short)).max(1);
    let by_length = u64::from(length - short) * 500 / span;
    let by_chance = rng.range_u64(0, 501);
    let per_mille = by_length + by_chance;
    least + (u64::from(most - least) * per_mille / 1000) as u16
}

/// Bolas' weights: the least most often, each more half as likely.
fn roll_count(rng: &mut Rng, least: u8, most: u8) -> u8 {
    let mut options = Vec::new();
    let mut weight = 1 << (most - least);
    for count in least..=most {
        options.push((count, weight));
        weight /= 2;
    }
    rng.pick_weighted(&options)
}
