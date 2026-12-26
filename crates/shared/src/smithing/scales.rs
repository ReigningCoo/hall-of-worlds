//! Dragon scales on the smith's bench (dragons plan PR 1): worked as an ingot is, but
//! only into scales for scale armour. They grew the shape they are, so Swage alone
//! trims and curves them, though a Forge step does no harm; then they are fitted to a
//! backing as metal ones are. Never welded, alloyed or quenched.

use super::{Blank, MetalNeeds, SmithRefused, Step, check_shaping, ingot_of, metal_needs};
use crate::item::{Item, Quality};
use crate::material::Material;
use crate::stock::Stock;

/// What dragon scales ask: a skilled smith, and tools that bite on them (first guesses).
const SCALE_NEEDS: MetalNeeds = MetalNeeds {
    skill: 55,
    tools: Some(Quality::Uncommon),
    always_lit: false,
};

/// What a smith can shape into a blank, and its grams: an ingot, or dragon scales.
pub fn workable(item: &Item) -> Option<(Material, u32)> {
    let scales = (item.stock())
        .filter(|stock| stock.stock == Stock::DragonScales)
        .map(|stock| (stock.material, stock.grams));
    ingot_of(item).or(scales)
}

/// What working `material` needs: a metal's own, or dragon scales'.
pub fn work_needs(material: Material) -> Option<MetalNeeds> {
    match material {
        Material::DragonScale => Some(SCALE_NEEDS),
        metal => metal_needs(metal),
    }
}

/// The first process's route for `blank` in `material`: a metal's
/// (`check_shaping`), or dragon scales' Swage, for scales alone.
pub fn check_shaping_of(
    blank: Blank,
    material: Material,
    steps: &[Step],
) -> Result<(), SmithRefused> {
    if material != Material::DragonScale {
        return check_shaping(blank, steps);
    }
    if blank != Blank::Scale {
        return Err(SmithRefused::OnlyScales);
    }
    if !steps.contains(&Step::Swage) {
        return Err(SmithRefused::MissingStep(Step::Swage));
    }
    let stray = |step: &&Step| !matches!(step, Step::Forge | Step::Swage);
    match steps.iter().find(stray) {
        Some(&stray) => Err(SmithRefused::StepNotHere(stray)),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests;
