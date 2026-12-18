//! Cooking by a hireling (companions' home plan PR 11): the recipe shown to
//! it from the panel, filled by the hireling from what it carries. A recipe
//! loaded from the Recipes tab (Make) is shown as it is, ghosts and all;
//! otherwise what the player put in is written down as a recipe.

use shared::cooking::{Ingredients, Recipe, RecipeStep};
use shared::item::Inventory;

use super::bench::{Bench, ROWS};
use super::kitchen::KitchenNow;

impl Bench {
    /// The recipe to show a hireling, if there are steps.
    pub(super) fn hireling_recipe(
        &self,
        carried: &Inventory,
        kitchen: &KitchenNow,
    ) -> Option<Recipe> {
        if self.steps.is_empty() {
            return None;
        }
        let loaded = self.steps.iter().any(|step| !step.wanted.is_empty())
            || self.wanted_sources.iter().any(Option::is_some);
        if !loaded {
            let order = self.order(1, kitchen);
            return carried.cooking_recipe(&order, &kitchen.storage, Ingredients::built_in());
        }
        let steps = (self.steps.iter())
            .map(|step| RecipeStep {
                tool: step.tool,
                column: step.column,
                row: step.row,
                height: step.height,
                inputs: step.wanted.clone(),
            })
            .collect();
        let recipe = Recipe {
            rows: ROWS as u8,
            sources: self.wanted_sources.to_vec(),
            steps,
        };
        Some(recipe.normalised())
    }
}
