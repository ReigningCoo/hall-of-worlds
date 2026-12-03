//! Rolling a part as asked (`give_form_to`'s arm for parts): its design, its
//! metal (any metal), a cask size for hoops; a weapon head's or prod's
//! weapon rolled whole, as Give Item would, from the metal and limits
//! asked. How many a smithing run makes of the counted ones.

use super::choices::weapon_metals;
use super::{Fitted, HeadOf, PartDesign, PartForm, designs};
use crate::cask::CaskSize;
use crate::creature::Size;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Field, Refused, RollRequest, give_form_to};
use crate::material::{Category, Material};
use crate::rng::{Rng, Seed};

/// Every kind of part, as `ItemKind::is_part`.
pub const PART_KINDS: [ItemKind; 8] = [
    ItemKind::Buckle,
    ItemKind::Rivets,
    ItemKind::WeaponHead,
    ItemKind::Arrowheads,
    ItemKind::BoltHeads,
    ItemKind::CaskHoops,
    ItemKind::CrossbowProd,
    ItemKind::Fittings,
];

/// How many of a counted part one smithing run makes; 1 for the rest.
pub fn batch(kind: ItemKind) -> u32 {
    match kind {
        ItemKind::Rivets => 20,
        ItemKind::Arrowheads | ItemKind::BoltHeads => 12,
        _ => 1,
    }
}

/// The metals a part can be of: every metal, alphabetically.
pub fn metals() -> Vec<Material> {
    let mut metals: Vec<Material> = (Material::ALL.into_iter())
        .filter(|material| material.category() == Category::Metal)
        .collect();
    metals.sort();
    metals
}

/// A part's metal when none is asked: the commoner smiths' metals.
pub fn dev_metal(rng: &mut Rng) -> Material {
    use Material::*;
    rng.pick_weighted(&[(Iron, 40), (Steel, 20), (Bronze, 20), (Brass, 20)])
}

/// The design asked for if `kind` comes in it, else one rolled; refused when
/// asked for one it doesn't.
fn design(rng: &mut Rng, kind: ItemKind, asked: Option<PartDesign>) -> Result<PartDesign, Refused> {
    let designs = designs(kind);
    match asked {
        Some(design) if designs.contains(&design) => Ok(design),
        Some(_) => Err(Refused(Field::Part)),
        None if designs.is_empty() => Err(Refused(Field::Part)),
        None => {
            let weighted: Vec<(PartDesign, u64)> = designs.iter().map(|&d| (d, 1)).collect();
            Ok(rng.pick_weighted(&weighted))
        }
    }
}

/// A part of `kind` as `request` asks, rolled from `rng` and `seed`; `size`
/// is a weapon head's or prod's weapon's. Refused, naming the option, when it
/// can't be made so.
pub fn part_to(
    rng: &mut Rng,
    kind: ItemKind,
    (size, quality, seed): (Option<Size>, Quality, Seed),
    request: &RollRequest,
    new_id: &mut dyn FnMut() -> Id,
) -> Result<PartForm, Refused> {
    let metal = match request.material {
        Some(metal) if metal.category() != Category::Metal => return Err(Refused(Field::Material)),
        Some(metal) => metal,
        None => dev_metal(rng),
    };
    // One type for `new_id`, so giving the weapon its form doesn't recurse
    // forever. Its metal, when none is asked, one the weapon takes.
    let fitted = |becomes: ItemKind, rng: &mut Rng, mut new_id: &mut dyn FnMut() -> Id| {
        let takes = weapon_metals(becomes, quality);
        let weighted: Vec<(Material, u64)> = takes.iter().map(|&metal| (metal, 1)).collect();
        let metal = match (request.material, weighted.is_empty()) {
            (Some(_), _) | (None, true) => metal,
            (None, false) => rng.pick_weighted(&weighted),
        };
        let mut weapon = Item::new(Id::stand_in(0), becomes);
        weapon.quality = Some(quality);
        let ask = RollRequest {
            material: Some(metal),
            limits: request.limits,
            ..RollRequest::NONE
        };
        give_form_to(&mut weapon, size, seed.derive("part"), &ask, &mut new_id)?;
        let form = weapon.form.ok_or(Refused(Field::Material))?;
        Ok(Box::new(Fitted {
            becomes: weapon.kind,
            size: weapon.made.size,
            weapon: form,
        }))
    };
    Ok(match kind {
        ItemKind::Rivets => PartForm::Rivets { metal },
        ItemKind::CrossbowProd => PartForm::Prod(fitted(ItemKind::Crossbow, rng, new_id)?),
        ItemKind::CaskHoops => {
            let sizes = CaskSize::ALL.map(|size| (size, 1));
            let size = request
                .cask_size
                .unwrap_or_else(|| rng.pick_weighted(&sizes));
            PartForm::CaskHoops { size, metal }
        }
        _ => match design(rng, kind, request.part)? {
            PartDesign::Buckle(shape) => PartForm::Buckle { shape, metal },
            PartDesign::Fitting(fitting) => PartForm::Fittings { fitting, metal },
            PartDesign::Head(head) if kind == ItemKind::BoltHeads => {
                PartForm::BoltHeads { head, metal }
            }
            PartDesign::Head(head) => PartForm::Arrowheads { head, metal },
            PartDesign::Weapon(head) => {
                let fitted = fitted(head.kind(), rng, new_id)?;
                // Limits may have made it another family's: still a head?
                if HeadOf::of(fitted.becomes).is_none() {
                    return Err(Refused(Field::Limits));
                }
                PartForm::Head(fitted)
            }
        },
    })
}
