use super::*;
use crate::fermentation::{Base, Drink, Sweetness};
use crate::id::Id;
use crate::item::Quality;

fn drink(base: Base, strength: u32) -> Liquid {
    Liquid::Drink(Box::new(Drink {
        base,
        strength,
        sweetness: Sweetness::Dry,
        quality: Quality::Common,
        vinegar: 0,
    }))
}

fn retort(liquids: Vec<Liquid>) -> Formula {
    Formula {
        source: None,
        steps: vec![FormulaStep::Retort {
            liquids,
            solid: None,
        }],
    }
}

#[test]
fn a_formulas_drinks_must_be_ones_that_can_be_made() {
    let cider = || Base::Fruit("apple".to_owned());
    assert_eq!(retort(vec![drink(cider(), 60)]).fits(), Ok(()));
    let ale = Base::Grain("barley".to_owned());
    assert_eq!(retort(vec![drink(ale, 60)]).fits(), Ok(()));
    let unknown = Base::Fruit("no such fruit".to_owned());
    let refused = Err(FormulaRefused::Drink);
    assert_eq!(retort(vec![drink(unknown.clone(), 60)]).fits(), refused);
    assert_eq!(
        retort(vec![drink(cider(), PURE_STRENGTH + 1)]).fits(),
        refused
    );
    let fed = Formula {
        source: None,
        steps: vec![FormulaStep::Alembic {
            alcohol: Some(drink(unknown, 60)),
        }],
    };
    assert_eq!(fed.fits(), refused);
}

#[test]
fn orders_have_a_most_of_everything() {
    let order = |steps| AlchemyOrder {
        bench: None,
        source: None,
        steps,
        count: 1,
    };
    let herbs = |count| OrderStep::Mortar {
        herbs: vec![Id::for_test(1); count],
        solvent: None,
    };
    let liquids = |count| OrderStep::Retort {
        liquids: vec![Id::for_test(1); count],
        solid: None,
    };
    assert_eq!(order(vec![herbs(MOST_HERBS)]).fits(), Ok(()));
    assert_eq!(
        order(vec![herbs(MOST_HERBS + 1)]).fits(),
        Err(Refused::TooBig)
    );
    let most = order(vec![liquids(RETORT_UNITS); MOST_FORMULA_STEPS]);
    assert_eq!(most.fits(), Ok(()));
    let more = order(vec![liquids(RETORT_UNITS + 1)]);
    assert_eq!(more.fits(), Err(Refused::TooMuchLiquid));
    let long = order(vec![OrderStep::Pelican; MOST_FORMULA_STEPS + 1]);
    assert_eq!(long.fits(), Err(Refused::TooBig));
}
