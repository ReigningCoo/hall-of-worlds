//! One run of a cooking order by anyone's hands (`hands.rs`): a player's
//! Cook (`cook.rs`) or a hireling cooking for its owner (companions' home
//! plan PR 11). Checked against what they carry and the kitchen found for
//! them (`cook_kitchen.rs`); when it is run the ingredients are used up
//! (`cook_use.rs`), fungi handled, the chance and luck rolled from a fresh
//! seed, each output given as a Dish or an intermediate with the culture put
//! in if one ferments, a lit hearth's Ash given, each step's sub-skill
//! practised and its tool worn. A run that works is remembered in their
//! recipe book as an own recipe.

use bevy::prelude::*;
use shared::alchemy::CERTAIN;
use shared::cooking::{
    COOK_PRACTICE, Checked, CookOrder, CookingSkills, DishName, Dishes, Ingredients, Outcome,
    heat_seconds, outcome,
};
use shared::crafting_bench::hearth_ash;
use shared::food::food_item;
use shared::fungus::Fungi;
use shared::item::{Item, ItemKind};
use shared::protocol::Cooked;
use shared::rng::Seed;

use super::bench::wear_tool;
use super::hands::Hands;
use crate::ServerWorld;
use crate::ids::new_id;
use cook_kitchen::KitchenHere;
use cook_use::{use_up, uses_inns};

pub(crate) mod cook_kitchen;
mod cook_use;

/// What one run of `order` makes at `here` from what `hands` carry, or
/// `None` if it can't be run now.
pub(crate) fn check_cook(
    hands: &impl Hands,
    order: &CookOrder,
    here: &KitchenHere,
) -> Option<Checked> {
    let skills = CookingSkills::of(hands.skills());
    let checked = hands.inventory().check_cooking(
        order,
        here.kitchen(),
        Ingredients::built_in(),
        Dishes::built_in(),
        skills,
    );
    match checked {
        Ok(checked) => Some(checked),
        Err(why) => {
            debug!("Not cooking: {why:?}");
            None
        }
    }
}

/// What a run made: its first output, as told, and the Ash left.
pub(crate) struct CookRan {
    pub(crate) made: Cooked,
    pub(crate) ash: u32,
}

/// Runs `order` once, already checked (`check_cook`).
pub(crate) fn cook_run(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    (order, here, checked): (&CookOrder, &KitchenHere, &Checked),
    tick: u64,
) -> CookRan {
    for key in &checked.fungi {
        if let Some(def) = Fungi::built_in().get(key) {
            hands.handle_fungus(def, tick);
        }
    }
    // Read before the run takes anything, for the recipe book.
    let ingredients = Ingredients::built_in();
    let own = (hands.inventory()).cooking_recipe(order, &here.storage, ingredients);
    let inns = uses_inns(hands, order, here);
    use_up(hands, world, order, here);
    let mut rng = Seed::new(new_id().seed().value()).rng();
    let chance_roll = rng.range_u64(0, u64::from(CERTAIN)) as u32;
    let luck_roll = rng.range_u64(0, u64::from(CERTAIN)) as u32;
    let planned = &checked.planned;
    let made = match outcome(planned, chance_roll, luck_roll) {
        Outcome::Failed => Cooked::Failed,
        Outcome::Made { qualities } => {
            if let (Some(recipe), Some(last)) = (own, planned.outputs.last()) {
                hands
                    .book()
                    .remember_cooking(recipe, last.dish.name.clone());
            }
            for output in &planned.outputs {
                if let DishName::Real(dish) = &output.dish.name {
                    hands.deed(shared::tutorial::Deed::Cooked(dish.clone()));
                }
            }
            let made_at = Some(world.made_now());
            let mut items: Vec<Item> = (planned.outputs.iter().zip(qualities))
                .map(|(output, quality)| {
                    food_item(
                        output,
                        quality,
                        checked.culture,
                        ingredients,
                        new_id(),
                        made_at,
                    )
                })
                .collect();
            if inns {
                items.iter_mut().for_each(Item::made_from_inns);
            }
            let cultured = |item: &Item| {
                let rest = item.food().and_then(|food| food.rest.as_ref());
                rest.is_some_and(|rest| rest.culture.is_some())
            };
            if let Some(culture) = order.culture.filter(|_| items.iter().any(cultured)) {
                hands.inventory_mut().take_one(culture, &mut new_id);
            }
            let made = first_made(&items);
            for item in items {
                hands.give(world, item);
            }
            made
        }
    };
    let skills = CookingSkills::of(hands.skills());
    let ash = match here.lit_hearth() {
        true => hearth_ash(heat_seconds(&order.steps, skills)),
        false => 0,
    };
    if ash > 0 {
        let mut item = Item::new(new_id(), ItemKind::Ash);
        item.count = ash;
        if inns {
            item.made_from_inns();
        }
        hands.give(world, item);
    }
    for tool in &planned.practised {
        hands.practise(tool.sub_skill(), COOK_PRACTICE, tick);
        let tool = *tool;
        let serves = |item: &Item| shared::cooking::Tool::of_item(item.kind) == Some(tool);
        wear_tool(hands, world, here.bench, serves);
    }
    CookRan { made, ash }
}

/// What a run that worked tells: its first output's kind, count and
/// quality, and how many outputs there were.
fn first_made(items: &[Item]) -> Cooked {
    let Some(first) = items.first() else {
        return Cooked::Failed;
    };
    Cooked::Made {
        kind: first.kind,
        count: first.count,
        quality: first.quality.unwrap_or_default(),
        outputs: items.len() as u32,
    }
}
