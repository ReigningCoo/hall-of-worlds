use super::super::{RecipeInput, Source, Wanted};

#[test]
fn meat_counted_in_an_older_recipe_is_read_by_weight() {
    let read = |text: &str| ron::from_str::<RecipeInput>(text).unwrap();
    let meat = read(r#"Food(foods: [One(Meat, "cattle")], count: 2)"#);
    let foods = vec![Wanted::One(Source::Meat, "cattle".to_owned())];
    assert_eq!(
        meat,
        RecipeInput::Weighed {
            foods,
            grams: 1_000
        }
    );
    let bones = read(r#"Food(foods: [One(Part, "bones")], count: 3)"#);
    assert_eq!(bones.amount(), 300);
    // Others stay counted.
    let eggs = read("Food(foods: [Any(Egg)], count: 3)");
    assert!(matches!(eggs, RecipeInput::Food { count: 3, .. }));
}

#[test]
fn every_input_is_read_as_it_was_written() {
    let foods = |source| vec![Wanted::Any(source)];
    let inputs = [
        RecipeInput::Food {
            foods: foods(Source::Egg),
            count: 2,
        },
        RecipeInput::Liquid {
            foods: foods(Source::Milk),
            ml: 300,
        },
        RecipeInput::Water { ml: 200 },
        RecipeInput::Weighed {
            foods: foods(Source::Meat),
            grams: 450,
        },
    ];
    for input in inputs {
        let bytes = postcard::to_allocvec(&input).unwrap();
        assert_eq!(postcard::from_bytes::<RecipeInput>(&bytes), Ok(input));
    }
}
