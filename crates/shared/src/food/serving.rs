//! A Dish in servings: each of its counted stack one serving, eaten one at a
//! time.

use crate::cooking::Portion;

/// About what one serving weighs, in grams: a Dish of more is cut into
/// servings. First guess.
pub const SERVING_GRAMS: u32 = 300;

/// How many servings a dish of `grams` makes: at least 1.
pub fn servings(grams: u32) -> u32 {
    ((grams + SERVING_GRAMS / 2) / SERVING_GRAMS).max(1)
}

/// How many times its food's weight a dish counts for its servings at most:
/// a serving is at least a quarter food, so more water makes each serving
/// larger, never more of them. Real dishes' soups hold about a third food.
const FOOD_TIMES: u32 = 4;

/// How many servings a dish of these portions makes (`servings`), its water
/// counted only up to `FOOD_TIMES` its food.
pub fn servings_of(portions: &[Portion]) -> u32 {
    let (mut food, mut all) = (0u32, 0u32);
    for portion in portions {
        let grams = match portion {
            Portion::Food { grams, .. } => {
                food = food.saturating_add(*grams);
                *grams
            }
            Portion::Water { ml } => *ml,
        };
        all = all.saturating_add(grams);
    }
    servings(all.min(food.saturating_mul(FOOD_TIMES)))
}

/// One serving's share of `portions`, cut `servings` ways (each at least a
/// gram or a ml).
pub(super) fn one_serving(portions: &[Portion], servings: u32) -> Vec<Portion> {
    let cut = |amount: u32| amount.div_ceil(servings.max(1)).max(1);
    (portions.iter())
        .map(|portion| match portion {
            Portion::Food {
                source,
                key,
                grams,
                quality,
            } => Portion::Food {
                source: *source,
                key: key.clone(),
                grams: cut(*grams),
                quality: *quality,
            },
            Portion::Water { ml } => Portion::Water { ml: cut(*ml) },
        })
        .collect()
}
