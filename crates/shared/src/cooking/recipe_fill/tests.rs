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
