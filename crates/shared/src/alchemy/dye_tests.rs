//! Dyes through Alchemy (tailoring plan PR 2): a Grind extracted in a Retort
//! makes Dye, Alum fixes it, Alum Stone leached and distilled makes Alum.

use super::*;
use crate::dye::Tint;
use crate::dyestuff::{Dyeing, Dyestuff, Mordant, new_item};
use crate::herb::{Herbs, Rgb};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::ItemForm;
use crate::potion::{BottleForm, Liquid, Oil, Water};

const WATER: Liquid = Liquid::Water(Water::Plain);

fn dyeing(r: u8, b: u8, mordant: Mordant) -> Dyeing {
    Dyeing {
        colour: Rgb(r, 0, b),
        mordant,
    }
}

fn planned(steps: Vec<Step>) -> Result<Planned, Refused> {
    let process = Process {
        source: None,
        steps,
        at_bench: false,
    };
    plan(&process, AlchemySkills::default())
}

fn grind(dyes: Vec<Dyeing>) -> Step<'static> {
    Step::Grind { dyes, dirty: false }
}

fn retort(waters: usize, solid: Option<Solid>) -> Step<'static> {
    Step::Retort {
        liquids: vec![WATER; waters],
        solid,
    }
}

#[test]
fn dyestuffs_ground_and_extracted_make_dye() {
    let dyes = vec![dyeing(200, 0, Mordant::Alum), dyeing(0, 101, Mordant::None)];
    let made = planned(vec![grind(dyes.clone()), retort(5, None)]).unwrap();
    // Averaged, halves up; unfixed, as madder-like red wants alum; two
    // dyestuffs give at most four bottles.
    let tint = Tint {
        colour: Rgb(100, 0, 51),
        fixed: false,
    };
    assert_eq!(made.product, Product::Dye { tint, bottles: 4 });
    assert_eq!(made.quality, Some(Quality::Common));
    assert_eq!(made.practised, vec![Apparatus::Mortar, Apparatus::Retort]);
    let fixed = planned(vec![grind(dyes), retort(1, Some(Solid::Alum))]).unwrap();
    let tint = Tint {
        fixed: true,
        ..tint
    };
    assert_eq!(fixed.product, Product::Dye { tint, bottles: 1 });
}

#[test]
fn a_dye_wanting_no_mordant_is_fixed_and_a_pelican_purifies_it() {
    let steps = vec![
        grind(vec![dyeing(40, 90, Mordant::None)]),
        retort(1, None),
        Step::Pelican,
        Step::Pelican,
    ];
    let made = planned(steps).unwrap();
    assert!(matches!(made.product, Product::Dye { tint, .. } if tint.fixed));
    assert_eq!(made.quality, Some(Quality::Uncommon));
}

#[test]
fn a_grind_without_water_or_through_the_wrong_apparatus_is_refused() {
    let red = || grind(vec![dyeing(200, 0, Mordant::None)]);
    assert_eq!(planned(vec![red()]).unwrap().product, Product::Nothing);
    assert_eq!(planned(vec![grind(vec![])]), Err(Refused::NoHerbs));
    let oiled = Step::Retort {
        liquids: vec![Liquid::Oil(Oil::Nut)],
        solid: None,
    };
    assert_eq!(planned(vec![red(), oiled]), Err(Refused::Dye));
    let distilled = vec![red(), retort(1, None), Step::Alembic { fed: None }];
    assert_eq!(planned(distilled), Err(Refused::Dye));
    assert_eq!(
        planned(vec![red(), retort(1, None), Step::Cupel]),
        Err(Refused::Dye)
    );
    assert_eq!(
        planned(vec![retort(1, None), red()]),
        Err(Refused::MortarNotFirst)
    );
}

#[test]
fn alum_fixes_only_dye() {
    assert_eq!(
        planned(vec![retort(1, Some(Solid::Alum))]),
        Err(Refused::Solid)
    );
}

#[test]
fn alum_stone_leached_and_distilled_leaves_alum() {
    let made = planned(vec![
        retort(2, Some(Solid::AlumStone)),
        Step::Alembic { fed: None },
    ])
    .unwrap();
    assert_eq!((made.product, made.alum), (Product::Nothing, ALUM_A_STONE));
    // Leached but never distilled: none yet.
    let leached = planned(vec![retort(1, Some(Solid::AlumStone))]).unwrap();
    assert_eq!(leached.alum, 0);
    // The stone needs water.
    let dry = vec![retort(1, None), retort(0, Some(Solid::AlumStone))];
    assert_eq!(planned(dry), Err(Refused::NoLiquid));
}

#[test]
fn alum_and_its_stone_are_solids() {
    let alum = Item::new(Id::for_test(1), ItemKind::Alum);
    let stone = Item::new(Id::for_test(2), ItemKind::AlumStone);
    assert_eq!(Solid::of_item(&alum), Some(Solid::Alum));
    assert_eq!(Solid::of_item(&stone), Some(Solid::AlumStone));
}

fn bottle(liquid: Liquid, count: u32, id: u128) -> Item {
    let mut bottle = Item::new(Id::for_test(id), ItemKind::Bottle);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(Some(liquid), 3)));
    bottle.count = count;
    bottle
}

#[test]
fn an_order_grinding_with_water_is_a_grind() {
    let mut carried = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for item in [
        new_item(Dyestuff::Indigo, 2, Id::for_test(1), None),
        bottle(WATER, 3, 2),
        Item::new(Id::for_test(3), ItemKind::MortarAndPestle),
        Item::new(Id::for_test(4), ItemKind::Retort),
        Item::new(Id::for_test(5), ItemKind::Alum),
    ] {
        carried
            .give(item, StackLimits::default(), stand_ins)
            .unwrap();
    }
    let id = |kind: ItemKind| {
        carried
            .stacks_where(|top| top.kind == kind)
            .next()
            .unwrap()
            .0
            .id
    };
    let (indigo, water, alum) = (
        id(ItemKind::Dyestuff),
        id(ItemKind::Bottle),
        id(ItemKind::Alum),
    );
    let order = AlchemyOrder {
        bench: None,
        source: None,
        steps: vec![
            OrderStep::Mortar {
                herbs: vec![indigo],
                solvent: Some(water),
            },
            OrderStep::Retort {
                liquids: vec![water, water],
                solid: Some(alum),
            },
        ],
        count: 1,
    };
    let herbs = Herbs::built_in();
    let checked = carried.check_alchemy(&order, &herbs, AlchemySkills::default());
    let checked = checked.unwrap();
    let tint = Tint {
        colour: Dyestuff::Indigo.dyeing().colour,
        fixed: true,
    };
    assert_eq!(checked.planned.product, Product::Dye { tint, bottles: 2 });
    assert!(checked.herbs.is_empty());
    // A herb that doesn't dye can't be ground with water.
    let wrong = AlchemyOrder {
        steps: vec![OrderStep::Mortar {
            herbs: vec![water],
            solvent: Some(water),
        }],
        ..order
    };
    let refused = carried.check_alchemy(&wrong, &herbs, AlchemySkills::default());
    assert_eq!(refused, Err(OrderRefused::Dyestuff));
}
