//! A formula made from the Codex: filled from what is carried, the rest
//! ghosts that fill themselves, take a drop, or are given up; Write's name.

use shared::alchemy::{Formula, FormulaStep, Known};
use shared::herb::{HerbKnowledge, Herbs};
use shared::id::Id;
use shared::item::{Inventory, Item, ItemKind, StackLimits};
use shared::item_form::ItemForm;
use shared::potion::{BottleForm, Liquid, Water};

use super::bench::Bench;
use super::codex::TABS;
use super::write::{automatic_name, writable};

fn water(id: u128, count: u32) -> Item {
    let mut bottle = Item::new(Id::for_test(id), ItemKind::Bottle);
    let form = BottleForm::new(Some(Liquid::Water(Water::Plain)), 1);
    bottle.form = Some(ItemForm::Bottle(form));
    bottle.count = count;
    bottle
}

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut shared::id::stand_ins();
    for item in items {
        let limits = StackLimits::default();
        inventory.give(item, limits, stand_ins).unwrap();
    }
    inventory
}

/// A Mortar of the first herb, dry, then a Retort of two Plain Waters.
fn formula(herbs: &Herbs) -> Formula {
    let key = herbs.iter().next().unwrap().key.clone();
    Formula {
        source: None,
        steps: vec![
            FormulaStep::Mortar {
                herbs: vec![shared::alchemy::HerbKey {
                    ingredient: shared::brewing::Ingredient::Herb,
                    key,
                }],
                solvent: None,
            },
            FormulaStep::Retort {
                liquids: vec![Liquid::Water(Water::Plain); 2],
                solid: None,
            },
        ],
    }
}

#[test]
fn make_fills_what_is_carried_and_ghosts_the_rest() {
    let herbs = Herbs::built_in();
    let formula = formula(&herbs);
    let carried = carrying(vec![water(1, 2)]);
    let mut bench = Bench::default();
    bench.load(&formula, &carried);
    // Both waters from the one stack of two; the herb missing.
    assert_eq!(bench.steps[1].inputs.0.len(), 2);
    assert_eq!(bench.steps[0].ghosts(&carried).len(), 1);
    assert!(bench.missing_any(&carried));

    // Picked up: it fills itself.
    let def = herbs.iter().next().unwrap();
    let herb = shared::herb::new_item(def, 2, Id::for_test(2), None);
    let carried = carrying(vec![water(1, 2), herb]);
    assert!(bench.top_up(&carried));
    assert!(!bench.missing_any(&carried));
    let (written, _) = writable(&bench, &carried, &herbs, Default::default()).expect("whole");
    assert_eq!(written, formula);
}

#[test]
fn a_ghost_given_up_is_gone_and_one_water_is_not_enough_twice() {
    let herbs = Herbs::built_in();
    let carried = carrying(vec![water(1, 1)]);
    let mut bench = Bench::default();
    bench.load(&formula(&herbs), &carried);
    // One bottle can't be listed twice.
    assert_eq!(bench.steps[1].inputs.0.len(), 1);
    assert_eq!(bench.steps[1].ghosts(&carried).len(), 1);
    bench.give_up(&carried, (1, 0));
    assert!(bench.steps[1].ghosts(&carried).is_empty());
    assert!(writable(&bench, &carried, &herbs, Default::default()).is_err());
}

#[test]
fn the_automatic_name_says_what_it_makes() {
    let herbs = Herbs::built_in();
    let planned = formula(&herbs).check(&herbs, Default::default()).unwrap();
    let known = Known {
        herbs: &HerbKnowledge::default(),
        fungi: &Default::default(),
    };
    let name = automatic_name(&planned, known);
    assert!(
        name.starts_with("Potion") || name.starts_with("Nothing"),
        "{name}"
    );
    assert_eq!(TABS, ["Mix", "Codex"]);
}
