//! Formulas: written from an order by kinds, checked by the rules on
//! stand-ins, and what each step asks of carried items.

use super::*;
use crate::brewing::Ingredient;
use crate::herb::Herbs;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, StackLimits};
use crate::item_form::ItemForm;
use crate::potion::{BottleForm, Liquid, Oil, Water};

fn bottle(liquid: Liquid, id: u128) -> Item {
    let mut bottle = Item::new(Id::for_test(id), ItemKind::Bottle);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(Some(liquid), 3)));
    bottle.count = 2;
    bottle
}

fn first_herb(herbs: &Herbs) -> String {
    herbs.iter().next().unwrap().key.clone()
}

fn carried(herbs: &Herbs) -> Inventory {
    let key = first_herb(herbs);
    let def = herbs.get(&key).unwrap();
    let mut inventory = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for item in [
        crate::herb::new_item(def, 3, Id::for_test(1), None),
        bottle(Liquid::Oil(Oil::Nut), 2),
        bottle(Liquid::Water(Water::Plain), 3),
        Item::new(Id::for_test(4), ItemKind::MortarAndPestle),
        Item::new(Id::for_test(5), ItemKind::Retort),
        Item::new(Id::for_test(6), ItemKind::Pelican),
    ] {
        let limits = StackLimits::default();
        inventory.give(item, limits, stand_ins).unwrap();
    }
    inventory
}

fn stack_where(carried: &Inventory, kind: ItemKind, liquid: Option<Liquid>) -> Id {
    let mut stacks = carried.stacks_where(|top| top.kind == kind);
    let found = stacks.find(|(stack, _)| {
        liquid.is_none() || stack.top().bottle().and_then(|b| b.liquid.clone()) == liquid
    });
    found.unwrap().0.id
}

fn order(carried: &Inventory) -> AlchemyOrder {
    let herb = stack_where(carried, ItemKind::Herb, None);
    let oil = stack_where(carried, ItemKind::Bottle, Some(Liquid::Oil(Oil::Nut)));
    let water = Liquid::Water(Water::Plain);
    let water = stack_where(carried, ItemKind::Bottle, Some(water));
    AlchemyOrder {
        bench: None,
        source: None,
        steps: vec![
            OrderStep::Mortar {
                herbs: vec![herb],
                solvent: Some(oil),
            },
            OrderStep::Retort {
                liquids: vec![water, water],
                solid: None,
            },
            OrderStep::Pelican,
        ],
        count: 1,
    }
}

#[test]
fn an_order_is_written_by_kinds() {
    let herbs = Herbs::built_in();
    let carried = carried(&herbs);
    let formula = Formula::of_order(&order(&carried), &carried).expect("a formula");
    let key = HerbKey {
        ingredient: Ingredient::Herb,
        key: first_herb(&herbs),
    };
    let water = Liquid::Water(Water::Plain);
    assert_eq!(
        formula.steps,
        vec![
            FormulaStep::Mortar {
                herbs: vec![key.clone()],
                solvent: Some(Liquid::Oil(Oil::Nut)),
            },
            FormulaStep::Retort {
                liquids: vec![water.clone(), water.clone()],
                solid: None,
            },
            FormulaStep::Pelican,
        ]
    );
    let wanted = formula.steps[0].wanted();
    assert_eq!(wanted[0], Wanted::Herb(key));
    assert_eq!(formula.steps[1].wanted().len(), 2);
    let herb = carried
        .find(stack_where(&carried, ItemKind::Herb, None))
        .unwrap();
    assert!(wanted[0].takes(herb.top()));
    assert!(!wanted[1].takes(herb.top()));
}

#[test]
fn a_formula_is_checked_by_the_rules() {
    let herbs = Herbs::built_in();
    let carried = carried(&herbs);
    let skills = AlchemySkills::default();
    let formula = Formula::of_order(&order(&carried), &carried).unwrap();
    let checked = carried.check_alchemy(&order(&carried), &herbs, skills);
    let planned = formula.check(&herbs, skills).expect("allowed");
    assert_eq!(planned.product, checked.unwrap().planned.product);

    let retort_first = Formula {
        source: None,
        steps: vec![FormulaStep::Pelican],
    };
    let refused = retort_first.check(&herbs, skills);
    assert_eq!(
        refused.unwrap_err(),
        FormulaRefused::Rules(Refused::NothingToCirculate)
    );
    let unknown = Formula {
        source: None,
        steps: vec![FormulaStep::Mortar {
            herbs: vec![HerbKey {
                ingredient: Ingredient::Herb,
                key: "no-such-herb".to_owned(),
            }],
            solvent: None,
        }],
    };
    assert_eq!(
        unknown.check(&herbs, skills).unwrap_err(),
        FormulaRefused::UnknownHerb
    );
    let long = Formula {
        source: None,
        steps: vec![FormulaStep::Crucible; MOST_FORMULA_STEPS + 1],
    };
    assert_eq!(
        long.check(&herbs, skills).unwrap_err(),
        FormulaRefused::TooBig
    );
}

#[test]
fn drinks_match_by_what_they_were_made_from() {
    let water = Liquid::Water(Water::Plain);
    assert!(same_kind(&water, &water));
    assert!(!same_kind(&water, &Liquid::Water(Water::Salt)));
}
