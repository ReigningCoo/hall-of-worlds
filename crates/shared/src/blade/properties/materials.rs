//! Rolling what a blade is made of and how it is decorated, finer with better quality.

use super::Holding;
use crate::blade::Decoration;
use crate::item::Quality;
use crate::item_form::keep_only;
use crate::material::Material;
use crate::rng::Rng;

/// What is rolled for a blade's materials and decoration.
pub(super) struct MaterialRolls {
    pub(super) blade_metal: Material,
    pub(super) handle_material: Material,
    pub(super) fittings: Material,
    pub(super) decoration: Decoration,
}

/// The metals a blade is made of at this quality, by how often: finer with better work.
fn blade_metals(quality: Quality) -> [(Material, u64); 4] {
    let fine = quality as u64;
    [
        (Material::Iron, 80),
        (Material::Copper, 10),
        (Material::Silver, 2 + fine * 3),
        (Material::Gold, fine),
    ]
}

/// Whether a blade's blade may be of `metal` when asked for (a smith's
/// ingot, smithing plan PR 7): a metal rolled at all only as this quality
/// rolls it (gold with better work), and any other a smith works that holds
/// an edge (not tin, lead or zinc). Asked-for metals
/// never change what an unasked roll gives.
pub(crate) fn takes_blade_metal(quality: Quality, metal: Material) -> bool {
    let metals = blade_metals(quality);
    if let Some(&(_, weight)) = metals.iter().find(|&&(rolled, _)| rolled == metal) {
        return weight > 0;
    }
    let soft = matches!(
        metal,
        Material::Tin | Material::Lead | Material::Pewter | Material::Zinc
    );
    crate::smithing::metal_needs(metal).is_some() && !soft
}

/// The metals rolled for a blade at `quality`, `metal` alone when asked for
/// (`takes_blade_metal`), else by how often.
fn metals_for(quality: Quality, metal: Option<Material>) -> Vec<(Material, u64)> {
    let mut metals = blade_metals(quality).to_vec();
    if let Some(wanted) = metal
        && !metals
            .iter()
            .any(|&(rolled, weight)| rolled == wanted && weight > 0)
        && takes_blade_metal(quality, wanted)
    {
        metals.push((wanted, 1));
    }
    keep_only(&mut metals, metal);
    metals
}

/// `metal`, if asked for, is the blade's whenever this quality can have it.
pub(super) fn roll_materials(
    rng: &mut Rng,
    quality: Quality,
    holding: Holding,
    metal: Option<Material>,
) -> MaterialRolls {
    let held = holding.held;
    // Better work goes into finer things, more often.
    let fine = quality as u64;
    let metals = metals_for(quality, metal);
    let blade_metal = rng.pick_weighted(&metals);
    let handle_material = if held {
        rng.pick_weighted(&[
            (Material::Wood, 60),
            (Material::Bone, 25),
            (Material::Iron, 15),
        ])
    } else {
        Material::Wood
    };
    let fittings = rng.pick_weighted(&[
        (Material::Iron, 60),
        (Material::Copper, 25),
        (Material::Silver, 5 + fine * 5),
        (Material::Gold, 1 + fine * 3),
    ]);
    let decoration = rng.pick_weighted(&[
        (Decoration::Plain, 70),
        (Decoration::Engraved, 10 + fine * 8),
        (Decoration::Inlaid, 2 + fine * 5),
        (Decoration::Tasselled, 5),
    ]);
    MaterialRolls {
        blade_metal,
        handle_material,
        fittings,
        decoration,
    }
}
