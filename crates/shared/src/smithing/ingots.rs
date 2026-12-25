//! Ingots made from ingots (smithing plan PR 2): two welded and folded into
//! a pattern-welded one (the Weld step, its two input boxes), or melted
//! together in the Crucible into bronze, brass or steel (the Found step).

use super::{
    AlloyRefused, MOST_FOLDS, SmithRefused, Step, alloy, alloyed_grams, metal_needs,
    pattern::enough_stronger, steel, waste_percent, welded,
};
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};
use crate::material::Material;
use crate::stock::{Stock, StockForm, new_item};

/// An ingot's metal and grams, if it is a plain or patterned ingot of a
/// metal.
pub fn ingot_of(item: &Item) -> Option<(Material, u32)> {
    let stock = item.stock()?;
    let metal = metal_needs(stock.material).is_some();
    (stock.stock == Stock::Ingot && metal).then_some((stock.material, stock.grams))
}

/// The same of an ingot of one metal, which welding and alloying need.
pub fn plain_ingot(item: &Item) -> Result<(Material, u32), SmithRefused> {
    let plain = item.stock().and_then(StockForm::plain_ingot).is_some();
    ingot_of(item)
        .filter(|_| plain)
        .ok_or(SmithRefused::NotIngot)
}

/// Checks a weld: two plain ingots, a Weld step, folds within reason, enough
/// of the stronger metal. A pattern-welded ingot is welded no further.
pub fn check_weld(a: &Item, b: &Item, steps: &[Step], folds: u8) -> Result<(), SmithRefused> {
    let (one, two) = (plain_ingot(a)?, plain_ingot(b)?);
    if !steps.contains(&Step::Weld) {
        return Err(SmithRefused::MissingStep(Step::Weld));
    }
    if let Some(&stray) = steps
        .iter()
        .find(|&&step| !matches!(step, Step::Weld | Step::Forge))
    {
        return Err(SmithRefused::StepNotHere(stray));
    }
    if folds > MOST_FOLDS {
        return Err(SmithRefused::StepNotHere(Step::Weld));
    }
    match enough_stronger(one, two) {
        true => Ok(()),
        false => Err(SmithRefused::TooLittleStronger),
    }
}

/// The pattern-welded ingot two ingots make with `folds`, at `quality`
/// (rolled, `pattern_steps` already in it), less the welds' and folds' waste.
pub fn weld_ingot(
    a: (Material, u32),
    b: (Material, u32),
    (steps, folds): (&[Step], u8),
    quality: Quality,
    id: Id,
    made_at: Option<MadeAt>,
) -> Item {
    let (metal, pattern) = welded(a, b, folds);
    let grams = (a.1 + b.1) * (100 - waste_percent(steps, folds)) / 100;
    let form = ingot_form(metal, grams);
    new_item(
        StockForm {
            pattern: Some(pattern),
            textile: None,
            ..form
        },
        quality,
        id,
        made_at,
    )
}

/// What two metals in the Crucible make: an alloy of both, or steel from
/// iron and `kindling` pieces burnt with it (`b` none).
pub fn alloy_of(
    a: (Material, u32),
    b: Option<(Material, u32)>,
    kindling: u32,
) -> Result<Material, AlloyRefused> {
    match b {
        Some(b) => alloy(a, b),
        None => steel(a.0, a.1, kindling),
    }
}

/// The ingot alloying makes of `metal` from `grams` put in, at `quality`.
pub fn alloy_ingot(
    metal: Material,
    grams: u32,
    quality: Quality,
    id: Id,
    made_at: Option<MadeAt>,
) -> Item {
    new_item(
        ingot_form(metal, alloyed_grams(grams)),
        quality,
        id,
        made_at,
    )
}

fn ingot_form(metal: Material, grams: u32) -> StockForm {
    StockForm {
        stock: Stock::Ingot,
        material: metal,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    }
}
