//! A cooked order written down as a recipe (`Inventory::cooking_recipe`),
//! for the cook's recipe book (`recipe::RecipeBook::remember_cooking`): each
//! food by what it is and how many, butchered ones by the gram, liquids by
//! the millilitre, and the kind
//! of intermediate starting each row. Read before the order takes anything.

use super::{CookOrder, Ingredients, OrderInput, Recipe, RecipeInput, RecipeStep, Wanted};
use crate::item::{Inventory, Item};
use crate::potion::Liquid;
use crate::pour::Held;

impl Inventory {
    /// `order` as a recipe, from what is carried and in `storage` (a
    /// hearth's): `None` if a stack in it isn't there or isn't food.
    pub fn cooking_recipe(
        &self,
        order: &CookOrder,
        storage: &[Item],
        ingredients: &Ingredients,
    ) -> Option<Recipe> {
        let mut sources = Vec::new();
        for source in &order.sources {
            sources.push(match source {
                Some(id) => {
                    let carried = self.cook_stack(*id).map(Item::top);
                    let item = carried.or_else(|| storage.iter().find(|item| item.id == *id))?;
                    let rest = item.food()?.rest.as_ref()?.kind;
                    Some(rest)
                }
                None => None,
            });
        }
        let mut steps = Vec::new();
        for step in &order.steps {
            let inputs = (step.inputs.iter())
                .map(|input| self.recipe_input(input, ingredients))
                .collect::<Option<Vec<_>>>()?;
            steps.push(RecipeStep {
                tool: step.tool,
                column: step.column,
                row: step.row,
                height: step.height,
                inputs,
            });
        }
        let recipe = Recipe {
            rows: order.rows,
            sources,
            steps,
        };
        Some(recipe.normalised())
    }

    /// One input as a recipe's.
    fn recipe_input(&self, input: &OrderInput, ingredients: &Ingredients) -> Option<RecipeInput> {
        Some(match *input {
            OrderInput::Food { stack, count } => {
                let item = self.cook_stack(stack)?;
                let foods = food_wanted(item, ingredients)?;
                if item.top().butchered().is_some() {
                    // Whole pieces, whatever each weighs.
                    let taken = item.members().rev().take(count as usize);
                    let grams: u32 = taken.map(Item::own_weight).sum();
                    return Some(RecipeInput::Weighed { foods, grams });
                }
                RecipeInput::Food { foods, count }
            }
            OrderInput::Weighed { stack, grams } => RecipeInput::Weighed {
                foods: food_wanted(self.cook_stack(stack)?, ingredients)?,
                grams,
            },
            OrderInput::Liquid { stack, ml } => {
                let top = self.cook_stack(stack)?.top();
                match Held::of(top)?.liquid? {
                    Liquid::Water(water) if water.is_dirty() => return None,
                    Liquid::Water(_) => RecipeInput::Water { ml },
                    liquid => {
                        let def = ingredients.of_liquid(&liquid)?;
                        RecipeInput::Liquid {
                            foods: vec![Wanted::One(def.source, def.key.clone())],
                            ml,
                        }
                    }
                }
            }
            OrderInput::WaterFaced { ml } => RecipeInput::Water { ml },
        })
    }
}

/// The food a stack holds, as a recipe asks for it.
fn food_wanted(stack: &Item, ingredients: &Ingredients) -> Option<Vec<Wanted>> {
    let def = ingredients.of_item(stack.top())?;
    Some(vec![Wanted::One(def.source, def.key.clone())])
}
