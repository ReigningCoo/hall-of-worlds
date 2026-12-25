use super::super::*;
use super::CURD_PERCENT;
use crate::food::{Rest, servings_of};
use crate::item::Quality;

fn food(source: Source, key: &str, grams: u32) -> Portion {
    Portion::Food {
        source,
        key: key.into(),
        grams,
        quality: None,
    }
}

fn water(ml: u32) -> Portion {
    Portion::Water { ml }
}

fn made(steps: Vec<(Tool, Vec<Portion>)>, source: Option<Carried>) -> Output {
    let process = Process {
        rows: 1,
        sources: vec![source],
        steps: (steps.into_iter().enumerate())
            .map(|(at, (tool, portions))| Step::at(tool, at as u8, 0, portions))
            .collect(),
        heat: Heat::Hearth,
    };
    let (ingredients, dishes) = (Ingredients::built_in(), Dishes::built_in());
    let planned = plan(&process, ingredients, dishes, CookingSkills::default());
    planned.expect("made").outputs.remove(0)
}

fn potato() -> Portion {
    food(Source::Vegetable, "potato", 300)
}

#[test]
fn drained_water_makes_no_servings() {
    let fried = |ml| {
        let boil = vec![potato(), water(ml)];
        made(vec![(Tool::Cauldron, boil), (Tool::Pan, vec![])], None)
    };
    assert_eq!(fried(1000).portions, vec![potato()]);
    assert_eq!(servings_of(&fried(1000).portions), 1);
    assert_eq!(fried(1000), fried(100));
    // Water put in at the last step stays, and what a Cauldron takes on.
    let soup = made(vec![(Tool::Cauldron, vec![potato(), water(600)])], None);
    assert_eq!(soup.portions, vec![potato(), water(600)]);
}

#[test]
fn drained_water_never_comes_back() {
    let boil = vec![potato(), water(1000)];
    let mash = made(vec![(Tool::Cauldron, boil), (Tool::Mortar, vec![])], None);
    let carried = Carried {
        portions: mash.portions,
        history: mash.history,
    };
    let again = made(vec![(Tool::Cauldron, vec![water(50)])], Some(carried));
    assert_eq!(again.water, 50);
}

#[test]
fn dough_keeps_the_water_it_soaked_up() {
    let wheat = || food(Source::Vegetable, "wheat", 300);
    let bread = |ml| {
        let knead = vec![wheat(), water(ml)];
        made(vec![(Tool::Bowl, knead), (Tool::Oven, vec![])], None).portions
    };
    assert_eq!(bread(200), vec![wheat(), water(200)]);
    assert_eq!(bread(900), vec![wheat(), water(300)], "no more than that");
}

#[test]
fn stock_keeps_its_water() {
    let bones = food(Source::Part, "bones", 500);
    let boil = vec![bones.clone(), water(1000)];
    let stock = made(vec![(Tool::Cauldron, boil), (Tool::Sieve, vec![])], None);
    assert_eq!(Rest::of(&stock, Ingredients::built_in()), Some(Rest::Stock));
    assert_eq!(stock.portions, vec![bones, water(1000)]);
}

#[test]
fn a_sieve_takes_the_whey_once() {
    let curdled = vec![
        food(Source::Milk, "cattle", 1000),
        food(Source::Fruit, "lemon", 30),
    ];
    let steps = vec![(Tool::Cauldron, curdled), (Tool::Sieve, vec![])];
    let cheese = made(steps, None);
    let curd = 10 * CURD_PERCENT;
    let left = vec![
        food(Source::Milk, "cattle", curd),
        food(Source::Fruit, "lemon", 30),
    ];
    assert_eq!(cheese.portions, left);
    let carried = Carried {
        portions: cheese.portions,
        history: cheese.history,
    };
    let again = made(vec![(Tool::Sieve, vec![])], Some(carried));
    assert_eq!(again.portions, left);
}

#[test]
fn a_rested_or_spoiled_intermediate_moves_the_dish_one_step() {
    let quality = |raised, spoiled| {
        let history = History {
            raised,
            spoiled,
            ..History::default()
        };
        least_quality(Quality::Uncommon, BALANCED_ROLES, &history, 0, Heat::Hearth)
    };
    assert_eq!(quality(false, false), Quality::Uncommon);
    assert_eq!(quality(true, false), Quality::Rare);
    assert_eq!(quality(false, true), Quality::Common);
    assert_eq!(quality(true, true), Quality::Uncommon);
}
