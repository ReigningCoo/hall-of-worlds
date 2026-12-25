//! Cooking butchered pieces by weight: what comes off a stack of cuts, organs
//! or fat for so many grams, and a piece with some of it taken. A recipe asks
//! for 500 g of beef, which a cut of 30 kg gives without all of it going in.

use super::size::joined;
use super::{Ingredients, Portion};
use crate::item::Item;
use crate::item_form::ItemForm;

/// The next `grams` from the top of `stack` down (the oldest first), after
/// the `used` already taken: each piece it comes from with how much of it.
/// Less than `grams` if there isn't that much.
pub fn cuts(stack: &Item, used: u64, grams: u32) -> Vec<(&Item, u32)> {
    let (mut before, mut left) = (used, grams);
    let mut out = Vec::new();
    for piece in stack.members().rev() {
        let weight = piece.own_weight();
        let gone = u32::try_from(before).unwrap_or(u32::MAX).min(weight);
        before -= u64::from(gone);
        let taken = (weight - gone).min(left);
        left -= taken;
        if taken > 0 {
            out.push((piece, taken));
        }
    }
    out
}

/// The same as portions, alike ones added up. `None` for anything that isn't
/// a butchered piece used as food.
pub(super) fn cut_portions(
    stack: &Item,
    used: u64,
    grams: u32,
    ingredients: &Ingredients,
) -> Option<Vec<Portion>> {
    stack.top().butchered()?;
    let def = ingredients.of_item(stack.top())?;
    let portion = |(piece, grams): (&Item, u32)| Portion::Food {
        source: def.source,
        key: def.key.clone(),
        grams,
        quality: piece.material_quality(),
    };
    Some(joined(
        cuts(stack, used, grams).into_iter().map(portion).collect(),
    ))
}

/// A butchered piece with `grams` of it taken, the rest as it was. The item as
/// it was for anything else.
pub fn cut_down(piece: &Item, grams: u32) -> Item {
    let mut left = piece.clone();
    if let Some(ItemForm::Butchered(form)) = &mut left.form {
        form.grams = form.grams.saturating_sub(grams);
    }
    left
}

#[cfg(test)]
mod tests;
