//! A recipe filled from what someone carries (companions' home plan PR 11):
//! the order a hireling cooks when its owner shows it a recipe, each input
//! from its own stacks (`recipe_stacks`, its own grid first), water from
//! what it faces first, each row's intermediate from what it carries or the
//! hearth's storage, and a yeast it carries as the culture if asked for.
//! What one input takes of a stack isn't there for the next (`Given`).
//! `None` if anything is missing, or a step would take more stacks than it
//! may (`size`).

use std::collections::BTreeMap;

use super::{CookOrder, Kitchen, OrderInput, OrderStep, Recipe, RecipeInput};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind};
use crate::pour::{BOTTLE_ML, Held};

use super::Ingredients;
use super::size::inputs_fit;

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

/// What each stack has already given the order: items, grams or millilitres.
type Given = BTreeMap<Id, u32>;

impl Inventory {
    /// `recipe` as an order filled from what is carried.
    pub fn order_for_recipe(
        &self,
        recipe: &Recipe,
        fill: RecipeFill,
        ingredients: &Ingredients,
    ) -> Option<CookOrder> {
        let mut sources = Vec::new();
        // Each row starts from one of its own.
        let mut taken = Vec::new();
        for source in &recipe.sources {
            let found = match source {
                Some(rest) => Some(match self.intermediate_stack(*rest, &taken) {
                    Some(stack) => stack.id,
                    None => stored(fill.kitchen.storage, *rest, &taken)?,
                }),
                None => None,
            };
            taken.extend(found);
            sources.push(found);
        }
        let mut steps = Vec::new();
        let mut given = Given::new();
        for step in &recipe.steps {
            let mut inputs = Vec::new();
            for input in &step.inputs {
                inputs.extend(self.fill_input(
                    (input, ingredients),
                    fill.kitchen.water_faced,
                    &mut given,
                )?);
            }
            let inputs = joined_inputs(inputs);
            if !inputs_fit(&inputs) {
                return None;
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

    /// One input as what goes in, from as many stacks as it takes, of what
    /// they have not `given` yet.
    fn fill_input(
        &self,
        (input, ingredients): (&RecipeInput, &Ingredients),
        water_faced: bool,
        given: &mut Given,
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
            let gone = given.get(&stack.id).copied().unwrap_or(0);
            let (taken, put) = match input {
                RecipeInput::Food { .. } => {
                    let count = stack.count().saturating_sub(gone).min(left);
                    (
                        count,
                        OrderInput::Food {
                            stack: stack.id,
                            count,
                        },
                    )
                }
                RecipeInput::Weighed { .. } => {
                    let grams = stack.total_weight().saturating_sub(gone).min(left);
                    (
                        grams,
                        OrderInput::Weighed {
                            stack: stack.id,
                            grams,
                        },
                    )
                }
                RecipeInput::Liquid { .. } | RecipeInput::Water { .. } => {
                    let ml = liquid_from(stack, left, gone)?;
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
            given.insert(stack.id, gone.saturating_add(taken));
            left = left.saturating_sub(taken);
            out.push(put);
        }
        input.is_enough(input.amount() - left).then_some(out)
    }
}

/// How much of `left` ml one stack gives, `gone` ml of it given already:
/// whole bottles, else what a vessel or cask holds.
fn liquid_from(stack: &Item, left: u32, gone: u32) -> Option<u32> {
    let held = Held::of(stack.top())?;
    if stack.top().kind == ItemKind::Bottle {
        let there = stack.count().saturating_sub(gone / BOTTLE_ML);
        let bottles = left.div_ceil(BOTTLE_ML).min(there);
        return Some(bottles * BOTTLE_ML);
    }
    Some(held.ml.saturating_sub(gone).min(left))
}

/// A step's inputs with the water faced added up into one.
fn joined_inputs(inputs: Vec<OrderInput>) -> Vec<OrderInput> {
    let faced: u32 = (inputs.iter())
        .map(|input| match input {
            OrderInput::WaterFaced { ml } => *ml,
            _ => 0,
        })
        .fold(0, u32::saturating_add);
    let mut out = inputs;
    out.retain(|input| !matches!(input, OrderInput::WaterFaced { .. }));
    out.extend((faced > 0).then_some(OrderInput::WaterFaced { ml: faced }));
    out
}

/// An intermediate of this kind in the hearth's storage, not taken yet.
fn stored(storage: &[Item], rest: crate::food::Rest, taken: &[Id]) -> Option<Id> {
    let is_it = |item: &&Item| {
        (item.food())
            .and_then(|food| food.rest.as_ref())
            .is_some_and(|clock| clock.kind == rest)
    };
    (storage.iter().filter(is_it))
        .find(|item| !taken.contains(&item.id))
        .map(|item| item.id)
}

#[cfg(test)]
mod tests;
