use shared::cooking::{DishName, dish_recipe};
use shared::item::ItemKind;
use shared::recipe::{Craft, Entry, Own};

use super::picture::{dish_item, picture_id};

fn learnt(dish: &str) -> Entry {
    Entry::Learnt {
        craft: Craft::Cooking,
        dish: dish.to_owned(),
        scroll: true,
        favourite: false,
    }
}

#[test]
fn a_learnt_recipe_shows_its_dish() {
    let item = dish_item(&learnt("naan")).expect("a dish");
    assert_eq!(item.kind, ItemKind::Dish);
    let food = item.top().food().expect("food");
    assert_eq!(food.name(), "Naan");
}

#[test]
fn an_own_recipe_shows_what_it_made() {
    let recipe = dish_recipe("naan").expect("naan's").clone();
    let own = Own::Cooking {
        recipe,
        name: DishName::Real("naan".to_owned()),
        favourite: true,
    };
    let item = dish_item(&Entry::Own(own)).expect("a dish");
    assert_eq!(item.top().food().expect("food").name(), "Naan");
}

#[test]
fn every_row_has_its_own_stand_in() {
    assert!(picture_id(0).is_stand_in());
    assert_ne!(picture_id(0), picture_id(1));
}
