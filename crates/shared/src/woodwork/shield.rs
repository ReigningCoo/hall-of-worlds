//! Wooden shields (woodwork plan PR 9): boards glued edge to edge by
//! Joinery, laminated, or carved from one piece, wholly of wood. Each is
//! rolled as any shield in `SHIELD_ROLL_WOOD`, as finishing rolls every
//! product, then rolled again among the wooden designs and constructions in
//! the wood it was made from (`shield::roll_wooden`), from the same seed, so
//! weighing and finishing agree. Facings, metal rims and bosses come later
//! (Leatherwork, the metal-fitted PR).

use crate::item::Item;
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::rng::Seed;

/// The wood a shield is first rolled in: a face of linden is made in every
/// family.
pub const SHIELD_ROLL_WOOD: Material = Material::Linden;

/// `item`, if a shield, rolled again from `seed` as a wooden one of `wood`.
pub fn shield_in_wood(item: &mut Item, wood: Material, seed: Seed) {
    let size = item.made.size;
    if let Some(ItemForm::Shield(form)) = &mut item.form {
        let mut rng = seed.derive("wooden shield").rng();
        if let Some(wooden) = crate::shield::roll_wooden(&mut rng, size, wood) {
            **form = wooden;
        }
    }
}
