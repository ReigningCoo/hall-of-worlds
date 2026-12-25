//! `ItemForm::Tack`: the leather a piece of tack is made of (how it is
//! drawn), and rolling one and its size for a shop or Give Item.

use serde::{Deserialize, Serialize};

use super::{PACK_LIMITS, Tack};
use crate::creature::Size;
use crate::material::Material;
use crate::rng::Seed;

/// What a piece of tack is like beyond its kind and size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TackForm {
    /// Which piece it is (as its kind says).
    pub tack: Tack,
    /// The leather it is made of.
    pub leather: Material,
}

/// The leathers tack is rolled in.
pub const TACK_LEATHERS: [Material; 3] =
    [Material::Leather, Material::BuffLeather, Material::Suede];

/// `tack`'s form rolled from `seed`.
pub fn roll_form(tack: Tack, seed: Seed) -> TackForm {
    let mut rng = seed.derive("tack").rng();
    let leather = TACK_LEATHERS[rng.range_u64(0, TACK_LEATHERS.len() as u64) as usize];
    TackForm { tack, leather }
}

impl TackForm {
    /// What it weighs made for `size`: its kind's at Medium, by its size's
    /// quarters (straps and bags grow with the beast).
    pub fn grams_at(&self, size: Size) -> u32 {
        self.tack.kind().def().weight * size.quarters() / 4
    }
}

/// A size `tack` is made in, rolled from `seed`: one of its pack's rows.
pub fn roll_size(tack: Tack, seed: Seed) -> Size {
    let sizes: Vec<Size> = (PACK_LIMITS.iter())
        .filter(|row| row.0 == tack)
        .map(|row| row.1)
        .collect();
    let mut rng = seed.derive("tack size").rng();
    sizes[rng.range_u64(0, sizes.len() as u64) as usize]
}

/// A new piece of `tack`'s form and size, as Give Item, shops and crafts
/// ask: the size asked (a draft's) or one rolled, the leather asked or one
/// rolled.
pub fn tack_form(
    tack: Tack,
    size: Option<Size>,
    seed: Seed,
    leather: Option<Material>,
) -> (crate::item_form::ItemForm, Size) {
    let size = size.unwrap_or_else(|| roll_size(tack, seed));
    let mut form = roll_form(tack, seed);
    form.leather = leather.unwrap_or(form.leather);
    (crate::item_form::ItemForm::Tack(form), size)
}
