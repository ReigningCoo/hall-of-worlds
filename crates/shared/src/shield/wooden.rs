//! `roll_wooden`: a shield wholly of wood, as Woodwork makes it (woodwork
//! plan PR 9): only the wooden constructions (planks glued edge to edge,
//! laminated, carved from one piece), of designs whose grid allows one, its
//! face of the wood it was made from, bare, with no facing, rim or boss and
//! none of the metal extras. Facings of hide or leather wait for
//! Leatherwork, metal rims and bosses for the metal-fitted Woodwork PR.

use super::grid::STEP_CM;
use super::roll::{FAMILIES, mains};
use super::table::{Row, rows};
use super::{
    Boss, Construction, Design, Extra, Extras, Facing, Family, Paint, Pattern, Rim, ShieldForm,
};
use crate::creature::Size;
use crate::material::{Category, Material};
use crate::rng::Rng;

/// The constructions that are wood and nothing else.
pub const WOODEN_CONSTRUCTIONS: [Construction; 3] = [
    Construction::Planks,
    Construction::Laminated,
    Construction::Carved,
];

/// A row's wooden constructions: those it is made in whose main part may be
/// wood (a madu's carved horn is not).
fn wooden(row: &Row) -> Vec<(Construction, u64)> {
    (row.constructions.iter().copied())
        .filter(|(construction, _)| WOODEN_CONSTRUCTIONS.contains(construction))
        .filter(|&(construction, _)| {
            (mains(row, construction).iter())
                .any(|(material, _)| material.category() == Category::Wood)
        })
        .collect()
}

/// The rolled designs Woodwork can make wholly of wood.
pub fn wooden_designs() -> impl Iterator<Item = Design> {
    (rows())
        .filter(|row| row.weight > 0 && !wooden(row).is_empty())
        .map(|row| row.design)
}

/// A wooden shield of `wood` at `size`: a family by the usual weights among
/// those with a wooden design, a design by its weight, then its size and
/// make as any shield's, all within the wooden constructions. `None` only if
/// `wood` is no wood.
pub fn roll_wooden(rng: &mut Rng, size: Size, wood: Material) -> Option<ShieldForm> {
    if wood.category() != Category::Wood {
        return None;
    }
    let has_wooden = |family: Family| {
        rows().any(|row| row.family == family && row.weight > 0 && !wooden(row).is_empty())
    };
    let families: Vec<(Family, u64)> = (FAMILIES.into_iter())
        .filter(|&(family, _)| has_wooden(family))
        .collect();
    let family = rng.pick_weighted(&families);
    let designs: Vec<(&Row, u64)> = rows()
        .filter(|row| row.family == family && row.weight > 0 && !wooden(row).is_empty())
        .map(|row| (row, row.weight))
        .collect();
    let row = rng.pick_weighted(&designs);
    let (least, most) = row.height;
    let heights: Vec<u16> = (least..=most).step_by(usize::from(STEP_CM)).collect();
    let height = heights[rng.range_u64(0, heights.len() as u64) as usize];
    let widths = row.width.at(height);
    let width = widths[rng.range_u64(0, widths.len() as u64) as usize];
    let construction = rng.pick_weighted(&wooden(row));
    let grip = rng.pick_weighted(row.grips);
    let guige = rng.range_u64(0, 100) < row.guige;
    let profile = rng.pick_weighted(row.profiles);
    let paint = Paint::roll(rng, &[(Pattern::Bare, 1)]);
    Some(ShieldForm {
        design: row.design,
        height,
        width,
        construction,
        main: wood,
        facing: Facing::None,
        rim: Rim::None,
        boss: Boss::None,
        grip,
        guige,
        profile,
        extras: wooden_extras(row.extras),
        darts: row.hollow,
        paint,
        generic_only: size != Size::Medium,
        slung: false,
        placed: None,
    })
}

/// A design's extras that can be wood: a point or prongs carved, a staff;
/// spikes, a lantern and horns' steel tips left off.
fn wooden_extras(extras: Extras) -> Extras {
    (extras.iter())
        .filter(|extra| matches!(extra, Extra::Point | Extra::Prongs | Extra::Staff))
        .fold(Extras::NONE, Extras::with)
}

impl ShieldForm {
    /// Whether it is wholly of wood: a wooden construction and face, bare,
    /// with no facing, rim, boss or metal extra.
    pub fn is_all_wood(&self) -> bool {
        WOODEN_CONSTRUCTIONS.contains(&self.construction)
            && self.main.category() == Category::Wood
            && self.facing == Facing::None
            && self.rim == Rim::None
            && self.boss == Boss::None
            && !self
                .extras
                .iter()
                .any(|extra| matches!(extra, Extra::Spike | Extra::Lantern | Extra::Horns))
    }
}
