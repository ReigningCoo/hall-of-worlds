//! What an order takes of a stack of food, as portions: each of a stack at
//! its own weight and quality, as those are what is used.

use super::size::joined;
use super::{Ingredients, Portion};
use crate::item::Item;

/// The next `count` from the top of `stack`, after the `used` already taken,
/// as portions, alike ones added up. Fewer than `count` if there aren't that
/// many (the order is refused for that). `None` for something that isn't food.
pub(super) fn food_portions(
    stack: &Item,
    used: u64,
    count: u32,
    ingredients: &Ingredients,
) -> Option<Vec<Portion>> {
    let of = |item: &Item, count: u32| {
        let def = ingredients.of_item(item)?;
        Some(Portion::Food {
            source: def.source,
            key: def.key.clone(),
            grams: item.own_weight().saturating_mul(count),
            quality: item.material_quality(),
        })
    };
    if stack.is_counted() {
        return Some(vec![of(stack, count)?]);
    }
    // Taken from the top down, as `Inventory::lift_count` does.
    let (used, count) = (usize::try_from(used).ok()?, count as usize);
    let taken = stack.members().rev().skip(used).take(count);
    let portions: Option<Vec<Portion>> = taken.map(|one| of(one, 1)).collect();
    Some(joined(portions?))
}
