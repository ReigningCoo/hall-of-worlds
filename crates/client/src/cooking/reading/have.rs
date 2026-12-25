//! What of a recipe is to hand (recipes plan PR 4): each input carried in
//! enough (water faced counting as water), each tool carried or in the
//! kitchen (the Cooking panel's rule, `has_cooking_tool`), each row's
//! intermediate carried or in the hearth's storage. What is not is drawn red
//! in the grid and in the written steps.

use shared::cooking::{Ingredients, Recipe, RecipeInput, Wanted};
use shared::fungus::FungusKnowledge;
use shared::item::{Inventory, Quality};
use shared::item_text::KindToken;
use shared::lang::Lang;

use super::super::kitchen::KitchenNow;
use crate::common::kind_name;
use crate::widgets::ToolEdge;

/// Whether each part of a recipe is to hand.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Have {
    /// Per step, in the recipe's order: its tool.
    pub(super) tools: Vec<bool>,
    /// Per step: the quality of the tool it would use, for its outline.
    pub(super) qualities: Vec<Option<Quality>>,
    /// Per step, per input.
    pub(super) inputs: Vec<Vec<bool>>,
    /// Per row: its intermediate, or nothing asked.
    pub(super) sources: Vec<bool>,
}

impl Have {
    pub(super) fn of(recipe: &Recipe, carried: &Inventory, kitchen: &KitchenNow) -> Self {
        let ingredients = Ingredients::built_in();
        let input_there = |input: &RecipeInput| match input {
            RecipeInput::Water { .. } if kitchen.water_faced => true,
            _ => carried.has_recipe_input(input, ingredients),
        };
        let stored_rest = |rest| {
            (kitchen.storage.iter())
                .filter_map(|item| item.food()?.rest.as_ref())
                .any(|clock| clock.kind == rest)
        };
        Self {
            tools: (recipe.steps.iter())
                .map(|step| carried.has_cooking_tool(step.tool, kitchen.kitchen()))
                .collect(),
            qualities: (recipe.steps.iter())
                .map(|step| kitchen.used_quality(step.tool, carried))
                .collect(),
            inputs: (recipe.steps.iter())
                .map(|step| step.inputs.iter().map(input_there).collect())
                .collect(),
            sources: (recipe.sources.iter())
                .map(|source| {
                    source.is_none_or(|rest| carried.has_intermediate(rest) || stored_rest(rest))
                })
                .collect(),
        }
    }

    /// Whether this step's tool is to hand.
    pub(super) fn tool(&self, step: usize) -> bool {
        self.tools.get(step).copied().unwrap_or(true)
    }

    /// The outline of this step's tool: red when not to hand, else the
    /// quality of the one used.
    pub(super) fn tool_edge(&self, step: usize) -> ToolEdge {
        if !self.tool(step) {
            return ToolEdge::MISSING;
        }
        let quality = self.qualities.get(step).copied().flatten();
        ToolEdge::of(Some(quality.unwrap_or(Quality::Common)))
    }

    /// Whether this step's input is to hand.
    pub(super) fn input(&self, step: usize, input: usize) -> bool {
        (self.inputs.get(step))
            .and_then(|inputs| inputs.get(input))
            .copied()
            .unwrap_or(true)
    }

    /// Whether this row's intermediate is to hand (or none is asked).
    pub(super) fn source(&self, row: usize) -> bool {
        self.sources.get(row).copied().unwrap_or(true)
    }
}

/// The kind of item an input is written as: its usual food, or water.
pub(in crate::cooking) fn input_token(input: &RecipeInput) -> Option<KindToken> {
    match input {
        RecipeInput::Food { foods, .. }
        | RecipeInput::Liquid { foods, .. }
        | RecipeInput::Weighed { foods, .. } => foods.first().cloned().map(KindToken::Food),
        RecipeInput::Water { .. } => Some(KindToken::Water(None)),
    }
}

/// What foods are named by: the fungi the reader knows, and their language.
pub(in crate::cooking) type Naming<'a> = (&'a FungusKnowledge, &'a Lang);

/// An input's foods, by name: "Carrot", "Carrot or Parsnip", a fungus as far
/// as the reader knows it (`common::kind_name`), each name said once.
pub(in crate::cooking) fn foods_named(foods: &[Wanted], (known, lang): Naming) -> String {
    let mut names: Vec<String> = Vec::new();
    for food in foods {
        let name = kind_name(&KindToken::Food(food.clone()), known, lang);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(" or ")
}
