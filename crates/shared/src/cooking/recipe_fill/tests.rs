//! A recipe filled from what is carried (`Inventory::order_for_recipe`).

use super::super::*;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, StackLimits};
use crate::item_form::ItemForm;
use crate::livestock::Livestock;
use crate::potion::{BottleForm, Liquid, Water};

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

fn eggs(count: u32) -> Item {
    let hen = Livestock::built_in().get("chicken").unwrap();
    crate::farmyard::new_egg(hen, count, Id::for_test(1), None).unwrap()
}

fn water_bottles(count: u32) -> Item {
    let mut bottle = Item::new(Id::for_test(3), ItemKind::Bottle);
    let water = Some(Liquid::Water(Water::Plain));
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(water, 3)));
    bottle.count = count;
    bottle
}

fn whisked() -> Recipe {
    Recipe {
        rows: 1,
        sources: Vec::new(),
        steps: vec![RecipeStep {
            tool: Tool::Bowl,
            column: 0,
            row: 0,
            height: 1,
            inputs: vec![
                RecipeInput::Food {
                    foods: vec![Wanted::Any(Source::Egg)],
                    count: 2,
                },
                RecipeInput::Water { ml: 200 },
            ],
        }],
    }
}

fn fill(water_faced: bool) -> RecipeFill<'static> {
    RecipeFill {
        kitchen: Kitchen {
            water_faced,
            ..Kitchen::default()
        },
        bench: None,
        count: 3,
        culture: false,
    }
}

#[test]
fn each_input_comes_from_what_is_carried() {
    let carried = carrying(vec![eggs(3), water_bottles(2)]);
    let order = (carried.order_for_recipe(&whisked(), fill(false), Ingredients::built_in()))
        .expect("all there");
    assert_eq!(order.count, 3);
    let inputs = &order.steps[0].inputs;
    assert!(matches!(inputs[0], OrderInput::Food { count: 2, .. }));
    assert!(matches!(inputs[1], OrderInput::Liquid { ml: 200, .. }));
    let ingredients = Ingredients::built_in();
    let written = carried.cooking_recipe(&order, &[], ingredients).unwrap();
    let again = carried.order_for_recipe(&written, fill(false), ingredients);
    assert_eq!(again, Some(order), "written down and filled again alike");
}

#[test]
fn water_faced_comes_first_and_anything_missing_gives_nothing() {
    let carried = carrying(vec![eggs(3)]);
    let ingredients = Ingredients::built_in();
    assert!(
        carried
            .order_for_recipe(&whisked(), fill(false), ingredients)
            .is_none()
    );
    let order = carried
        .order_for_recipe(&whisked(), fill(true), ingredients)
        .unwrap();
    assert!(matches!(
        order.steps[0].inputs[1],
        OrderInput::WaterFaced { ml: 200 }
    ));
    let few = carrying(vec![eggs(1), water_bottles(2)]);
    assert!(
        few.order_for_recipe(&whisked(), fill(false), ingredients)
            .is_none()
    );
}

#[test]
fn a_liquid_just_short_is_enough_and_a_food_never_is() {
    let ingredients = Ingredients::built_in();
    let asking = |ml| {
        let mut recipe = whisked();
        recipe.steps[0].inputs[1] = RecipeInput::Water { ml };
        recipe
    };
    let four = carrying(vec![eggs(2), water_bottles(4)]);
    let order = (four.order_for_recipe(&asking(410), fill(false), ingredients)).expect("enough");
    assert!(matches!(
        order.steps[0].inputs[1],
        OrderInput::Liquid { ml: 400, .. }
    ));
    let short = four.order_for_recipe(&asking(430), fill(false), ingredients);
    assert!(short.is_none());
    // All of it goes in when it is there.
    let five = carrying(vec![eggs(2), water_bottles(5)]);
    let order = (five.order_for_recipe(&asking(410), fill(false), ingredients)).unwrap();
    assert!(matches!(
        order.steps[0].inputs[1],
        OrderInput::Liquid { ml: 500, .. }
    ));
}

/// A cut of beef weighing this much.
fn beef(grams: u32) -> Item {
    use crate::butchery::{ButcheredForm, Piece};
    let mut cut = Item::new(Id::for_test(4), ItemKind::Meat);
    cut.quality = Some(crate::item::Quality::Common);
    cut.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: "cattle".to_owned(),
        piece: Piece::Meat,
        name: "Beef".to_owned(),
        grams,
        coat: None,
    }));
    cut
}

#[test]
fn a_stew_takes_what_it_needs_of_a_whole_side_of_beef() {
    let (ingredients, dishes) = (Ingredients::built_in(), Dishes::built_in());
    let recipe = dish_recipe("beef_stew").unwrap();
    let mut items = vec![beef(32_500)];
    let mut asked = 0;
    for input in recipe.steps.iter().flat_map(|step| &step.inputs) {
        match input {
            RecipeInput::Weighed { grams, .. } => asked += grams,
            RecipeInput::Food { foods, count } => {
                let (source, key) = usual_food(&foods[0], ingredients).unwrap();
                assert_eq!(source, Source::Vegetable, "{key}");
                let def = crate::vegetable::Vegetables::built_in().get(&key).unwrap();
                let id = Id::for_test(100 + items.len() as u128);
                items.push(crate::vegetable::new_item(def, *count, id, None));
            }
            RecipeInput::Water { .. } => {}
            RecipeInput::Liquid { .. } => panic!("no milk in a stew"),
        }
    }
    assert!((1..2_000).contains(&asked));
    let carried = carrying(items);
    let kitchen = Kitchen {
        heat: Heat::Hearth,
        oven: true,
        tools: crate::crafting_bench::town_tools(),
        water_faced: true,
        ..Kitchen::default()
    };
    let fill = RecipeFill {
        kitchen,
        ..fill(true)
    };
    let order = (carried.order_for_recipe(recipe, fill, ingredients)).expect("all there");
    let taken = order.steps.iter().flat_map(|step| &step.inputs);
    let taken = taken.map(|input| match input {
        OrderInput::Weighed { grams, .. } => *grams,
        _ => 0,
    });
    assert_eq!(taken.sum::<u32>(), asked);
    let skills = CookingSkills::default();
    let checked = carried.check_cooking(&order, kitchen, ingredients, dishes, skills);
    let made = checked.unwrap().planned.outputs[0].dish.name.clone();
    assert_eq!(made, DishName::Real("beef_stew".to_owned()));
    assert_eq!(
        carried
            .cooking_recipe(&order, &[], ingredients)
            .map(|r| r.steps.len()),
        Some(recipe.steps.len())
    );
    // Too light a cut isn't enough.
    let little = carrying(vec![beef(asked - 1)]);
    let weighed = (recipe.steps.iter().flat_map(|step| &step.inputs))
        .find(|input| matches!(input, RecipeInput::Weighed { .. }))
        .unwrap();
    assert!(carried.has_recipe_input(weighed, ingredients));
    assert!(!little.has_recipe_input(weighed, ingredients));
}

#[test]
fn what_one_step_takes_of_a_stack_isnt_there_for_the_next() {
    let ingredients = Ingredients::built_in();
    let mut recipe = whisked();
    recipe.steps[0].inputs = vec![RecipeInput::Food {
        foods: vec![Wanted::Any(Source::Egg)],
        count: 1,
    }];
    let mut after = recipe.steps[0].clone();
    after.column = 1;
    recipe.steps.push(after);
    let stacks = |order: &CookOrder| {
        let inputs = order.steps.iter().flat_map(|step| &step.inputs);
        (inputs.map(|input| match input {
            OrderInput::Food { stack, count: 1 } => *stack,
            _ => panic!("one egg"),
        }))
        .collect::<Vec<_>>()
    };
    // Two eggs that don't stack, as one is finer.
    let mut fine = eggs(1);
    fine.id = Id::for_test(2);
    fine.quality = Some(crate::item::Quality::Epic);
    let two = carrying(vec![eggs(1), fine]);
    assert_eq!(two.items.len(), 2, "two stacks");
    let order = (two.order_for_recipe(&recipe, fill(false), ingredients)).expect("both there");
    let used = stacks(&order);
    assert_ne!(used[0], used[1]);
    // One stack of two gives both; a single egg isn't enough.
    let pair = carrying(vec![eggs(2)]);
    assert!((pair.order_for_recipe(&recipe, fill(false), ingredients)).is_some());
    let one = carrying(vec![eggs(1)]);
    assert!((one.order_for_recipe(&recipe, fill(false), ingredients)).is_none());
}
