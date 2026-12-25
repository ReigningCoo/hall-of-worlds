//! A recipe's input as written in saves: butchered foods were counted by the
//! cut before they were weighed, each cut meaning what a recipe took one to
//! weigh (`recipe_unit::weighed_unit`), so those are read as that many grams.

use serde::Deserialize;

use super::recipe_unit::weighed_unit;
use super::{RecipeInput, Wanted};

/// `RecipeInput` as read: the same kinds in the same order, as messages carry
/// one by its place in the list.
#[derive(Deserialize)]
pub enum SavedInput {
    Food { foods: Vec<Wanted>, count: u32 },
    Liquid { foods: Vec<Wanted>, ml: u32 },
    Water { ml: u32 },
    Weighed { foods: Vec<Wanted>, grams: u32 },
}

impl From<SavedInput> for RecipeInput {
    fn from(saved: SavedInput) -> Self {
        match saved {
            SavedInput::Food { foods, count } => {
                match foods.first().and_then(|food| weighed_unit(food.source())) {
                    Some(unit) => Self::Weighed {
                        foods,
                        grams: unit.saturating_mul(count),
                    },
                    None => Self::Food { foods, count },
                }
            }
            SavedInput::Liquid { foods, ml } => Self::Liquid { foods, ml },
            SavedInput::Water { ml } => Self::Water { ml },
            SavedInput::Weighed { foods, grams } => Self::Weighed { foods, grams },
        }
    }
}

#[cfg(test)]
mod tests;
