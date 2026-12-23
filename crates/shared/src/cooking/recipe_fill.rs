//! A recipe filled from what someone carries (companions' home plan PR 11):
//! the order a hireling cooks when its owner shows it a recipe, each input
//! from its own stacks (`recipe_stacks`, its own grid first), water from
//! what it faces first, each row's intermediate from what it carries or the
//! hearth's storage, and a yeast it carries as the culture if asked for.
//! `None` if anything is missing.

use super::{CookOrder, Kitchen, OrderInput, OrderStep, Recipe, RecipeInput};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind};
use crate::pour::{BOTTLE_ML, Held};

use super::Ingredients;

/// What filling a recipe needs besides what is carried.
#[derive(Clone, Copy, Debug)]
pub struct RecipeFill<'a> {
    pub kitchen: Kitchen<'a>,
    /// The hearth's cell, if it works at one (`CookOrder::bench`).
    pub bench: Option<(i64, i64)>,
    pub count: u32,
    /// Whether to put a carried yeast in as the culture.
    pub culture: bool,
}

impl Inventory {
    /// `recipe` as an order filled from what is carried.
    pub fn order_for_recipe(
        &self,
        recipe: &Recipe,
        fill: RecipeFill,
        ingredients: &Ingredients,
    ) -> Option<CookOrder> {
        let mut sources = Vec::new();
        for source in &recipe.sources {
            sources.push(match source {
                Some(rest) => Some(match self.intermediate_stack(*rest) {
                    Some(stack) => stack.id,
                    None => stored(fill.kitchen.storage, *rest)?,
                }),
                None => None,
            });
        }
        let mut steps = Vec::new();
        for step in &recipe.steps {
            let mut inputs = Vec::new();
            for input in &step.inputs {
                inputs.extend(self.fill_input(input, fill.kitchen.water_faced, ingredients)?);
            }
            steps.push(OrderStep {
                tool: step.tool,
                column: step.column,
                row: step.row,
                height: step.height,
                inputs,
            });
        }
        let culture = match fill.culture {
            true => (self.stacks_where(|top| top.kind == ItemKind::Yeast))
                .find(|(stack, _)| !self.is_worn(stack.id))
                .map(|(stack, _)| stack.id),
            false => None,
        };
        Some(CookOrder {
            bench: fill.bench,
            rows: recipe.rows,
            sources,
            steps,
            culture,
            count: fill.count,
        })
    }

    /// One input as what goes in, from as many stacks as it takes.
    fn fill_input(
        &self,
        input: &RecipeInput,
        water_faced: bool,
        ingredients: &Ingredients,
    ) -> Option<Vec<OrderInput>> {
        if let (RecipeInput::Water { ml }, true) = (input, water_faced) {
            return Some(vec![OrderInput::WaterFaced { ml: *ml }]);
        }
        let mut left = input.amount();
        let mut out = Vec::new();
        for stack in self.recipe_stacks(input, ingredients) {
            if left == 0 {
                break;
            }
            let (taken, put) = match input.is_liquid() {
                false => {
                    let count = stack.count().min(left);
                    (
                        count,
                        OrderInput::Food {
                            stack: stack.id,
                            count,
                        },
                    )
                }
                true => {
                    let ml = liquid_from(stack, left)?;
                    (
                        ml,
                        OrderInput::Liquid {
                            stack: stack.id,
                            ml,
                        },
                    )
                }
            };
            if taken == 0 {
                continue;
            }
            left = left.saturating_sub(taken);
            out.push(put);
        }
        input.is_enough(input.amount() - left).then_some(out)
    }
}

/// How much of `left` ml one stack gives: whole bottles, else what a vessel
/// or cask holds.
fn liquid_from(stack: &Item, left: u32) -> Option<u32> {
    let held = Held::of(stack.top())?;
    if stack.top().kind == ItemKind::Bottle {
        let bottles = left.div_ceil(BOTTLE_ML).min(stack.count());
        return Some(bottles * BOTTLE_ML);
    }
    Some(held.ml.min(left))
}

/// An intermediate of this kind in the hearth's storage.
fn stored(storage: &[Item], rest: crate::food::Rest) -> Option<Id> {
    let is_it = |item: &&Item| {
        (item.food())
            .and_then(|food| food.rest.as_ref())
            .is_some_and(|clock| clock.kind == rest)
    };
    storage.iter().find(is_it).map(|item| item.id)
}

#[cfg(test)]
mod tests;
