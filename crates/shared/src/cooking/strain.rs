//! What a step leaves behind of what it takes on: water drained by anything
//! but a Cauldron, and milk's whey through a Sieve. Only what is left weighs
//! in what is made, and so counts for its servings (`Output::portions`); it is
//! named, balanced and judged by all that went in.

use super::{Function, Ingredients, Portion, Source};

/// What milk leaves as curd once a Sieve has taken its whey, in percent of its
/// weight. First guess.
pub(super) const CURD_PERCENT: u32 = 20;

/// Takes the water out of `portions` but what dough's foods soak up, their own
/// weight at most (bread, noodles and boiled grain are part water). How many
/// millilitres went.
pub(super) fn drain(portions: &mut Vec<Portion>, ingredients: &Ingredients) -> u32 {
    let (mut water, mut soaking) = (0u32, 0u32);
    for portion in portions.iter() {
        match portion {
            Portion::Water { ml } => water = water.saturating_add(*ml),
            Portion::Food {
                source, key, grams, ..
            } => {
                let soaks = (ingredients.get(*source, key))
                    .is_some_and(|def| def.functions.contains(&Function::MakesDough));
                if soaks {
                    soaking = soaking.saturating_add(*grams);
                }
            }
        }
    }
    let kept = water.min(soaking);
    portions.retain(|portion| !matches!(portion, Portion::Water { .. }));
    portions.extend((kept > 0).then_some(Portion::Water { ml: kept }));
    water - kept
}

/// Leaves only the curd of the milk in `portions`.
pub(super) fn lose_whey(portions: &mut [Portion]) {
    for portion in portions {
        if let Portion::Food {
            source: Source::Milk,
            grams,
            ..
        } = portion
        {
            let curd = u64::from(*grams) * u64::from(CURD_PERCENT) / 100;
            *grams = (curd as u32).max(1);
        }
    }
}

#[cfg(test)]
mod tests;
