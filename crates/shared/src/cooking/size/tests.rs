use super::super::*;
use super::*;
use crate::item::Quality;

fn milk(grams: u32, quality: Option<Quality>) -> Portion {
    Portion::Food {
        source: Source::Milk,
        key: "cattle".to_owned(),
        grams,
        quality,
    }
}

#[test]
fn alike_portions_join_and_others_stay_apart() {
    let fine = Some(Quality::Rare);
    let portions = vec![
        milk(100, None),
        Portion::Water { ml: 50 },
        milk(200, fine),
        milk(30, None),
        Portion::Water { ml: 25 },
    ];
    let expected = vec![milk(130, None), Portion::Water { ml: 75 }, milk(200, fine)];
    assert_eq!(joined(portions), expected);
}

fn plan_of(sources: Vec<Option<Carried>>) -> Result<Planned, Refused> {
    let process = Process {
        rows: 1,
        sources,
        steps: vec![Step::at(Tool::Bowl, 0, 0, vec![milk(100, None)])],
        heat: Heat::Cold,
    };
    let (ingredients, dishes) = (Ingredients::built_in(), Dishes::built_in());
    plan(&process, ingredients, dishes, CookingSkills::default())
}

#[test]
fn working_an_intermediate_again_never_adds_a_portion() {
    let mut source = None;
    for times in 1..=10 {
        let planned = plan_of(vec![source.take()]).unwrap();
        let output = &planned.outputs[0];
        assert_eq!(output.portions, vec![milk(100 * times, None)]);
        assert_eq!(output.history.tools.len(), times as usize);
        source = Some(Carried {
            portions: output.portions.clone(),
            history: output.history.clone(),
        });
    }
}

#[test]
fn a_source_past_the_most_is_refused() {
    let carried = |portions, steps| {
        let history = History {
            tools: vec![Tool::Bowl; steps],
            ..History::default()
        };
        vec![Some(Carried { portions, history })]
    };
    let one = || vec![milk(1, None)];
    assert!(plan_of(carried(one(), MOST_HISTORY - 1)).is_ok());
    let long = plan_of(carried(one(), MOST_HISTORY));
    assert_eq!(long, Err(Refused::TooMuch));
    let many = plan_of(carried(vec![milk(1, None); MOST_PORTIONS + 1], 1));
    assert_eq!(many, Err(Refused::TooMuch));
    let heavy = plan_of(carried(vec![milk(MOST_GRAMS as u32, None)], 1));
    assert_eq!(heavy, Err(Refused::TooMuch));
}

/// Every real dish's recipe can be made on the panel and by a hireling.
#[test]
fn every_recipe_fits_its_steps() {
    for dish in Dishes::built_in().iter() {
        let Some(recipe) = dish_recipe(&dish.key) else {
            continue;
        };
        for step in &recipe.steps {
            let foods = step.inputs.iter().filter(|input| !input.is_liquid());
            let liquids = step.inputs.iter().filter(|input| input.is_liquid());
            assert!(foods.count() <= MOST_FOODS, "{}: foods", dish.key);
            assert!(liquids.count() <= MOST_LIQUIDS, "{}: liquids", dish.key);
        }
    }
}
