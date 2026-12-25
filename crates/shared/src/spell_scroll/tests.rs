use super::*;
use crate::alchemy::{AlchemySkills, Process, Product, Step as AlchemyStep, plan};
use crate::dyestuff::Dyestuff;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, StackLimits};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::potion::{BottleForm, Liquid, Water};
use crate::rng::Seed;
use crate::spell::{Effect, Spell, Spellbook, Step, Where, check};
use crate::stock::{Stock, StockForm};

fn heal() -> Spell {
    Spell::new(vec![Step::effects(&[(Effect::Heal, 1)])])
}

fn scroll(spell: Spell, id: u128) -> Item {
    new_item(SpellScrollForm { spell }, 1, Id::for_test(id), None)
}

#[test]
fn scrolls_are_one_cell_counted_and_stack_by_design() {
    let healing = scroll(heal(), 1);
    assert_eq!(healing.kind, ItemKind::SpellScroll);
    assert_eq!(healing.quality, None);
    assert!(healing.is_counted());
    assert_eq!(healing.shape().cells().count(), 1);
    assert_eq!(healing.own_weight(), SCROLL_GRAMS);
    let name = healing.spell_scroll().unwrap().name();
    assert!(name.starts_with("Scroll of "), "{name}");
    let limits = StackLimits::default();
    assert!(limits.room(&healing, &scroll(heal(), 2)) > 0);
    let light = Spell::new(vec![Step::effects(&[(Effect::Light, 1)])]);
    assert_eq!(limits.room(&healing, &scroll(light, 3)), 0);
}

#[test]
fn learning_keeps_locked_wheres_and_refuses_known_or_broken() {
    // A new book has Heal already.
    let mut book = Spellbook::default();
    assert_eq!(
        book.learn_scroll(&scroll(heal(), 1)),
        Err(ScrollRefused::Known)
    );
    let haste = Spell::new(vec![Step::effects(&[(Effect::Haste, 1)])]);
    assert_eq!(book.learn_scroll(&scroll(haste.clone(), 2)), Ok(()));
    assert!(book.knows(&haste));
    assert_eq!(book.learn(&haste), Err(ScrollRefused::Known));
    // A missile nobody without Magic can cast is still learnt.
    let missile = Spell::new(vec![
        Step::at(Where::Missile, 1),
        Step::effects(&[(Effect::Fire, 1)]),
    ]);
    assert!(check(&missile, None).is_err());
    assert_eq!(book.learn(&missile), Ok(()));
    let broken = Spell::new(vec![Step::at(Where::Touch, 1)]);
    assert_eq!(book.learn(&broken), Err(ScrollRefused::Broken));
    // Nor one whose Self can't go on its where.
    let me = crate::spell::Filters {
        caster: true,
        ..crate::spell::Filters::NONE
    };
    let missed = Spell::new(vec![
        Step::filtered(Where::Missile, 1, me),
        Step::effects(&[(Effect::Fire, 1)]),
    ]);
    assert_eq!(book.learn(&missed), Err(ScrollRefused::Broken));
    let other = Item::new(Id::for_test(9), ItemKind::Recipe);
    assert_eq!(book.learn_scroll(&other), Err(ScrollRefused::NotAScroll));
}

#[test]
fn every_beginner_spell_is_castable_by_anyone() {
    for spell in beginner_spells() {
        assert_eq!(check(&spell, None), Ok(()), "{spell:?}");
    }
    for n in 0..20 {
        assert!(beginner_spells().contains(&rolled_scroll(Seed::new(n)).spell));
    }
}

fn parchment(grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock: Stock::Leather,
        material: Material::Parchment,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    let mut item = Item::new(Id::for_test(id), ItemKind::Leather);
    item.form = Some(ItemForm::Stock(form));
    item
}

fn ink(left: u8, id: u128) -> Item {
    let mut bottle = Item::new(Id::for_test(id), ItemKind::Bottle);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(
        Some(Liquid::Ink(left)),
        3,
    )));
    bottle
}

#[test]
fn supplies_are_enough_parchment_and_the_emptiest_ink() {
    let mut carried = Inventory::default();
    assert_eq!(carried.scroll_supplies(), Err(ScribeRefused::NoParchment));
    let stand_ins = &mut crate::id::stand_ins();
    let mut give = |carried: &mut Inventory, item| {
        carried
            .give(item, StackLimits::default(), stand_ins)
            .unwrap();
    };
    // Too small a piece doesn't do; pieces alike join into one.
    give(&mut carried, parchment(10, 1));
    assert_eq!(carried.scroll_supplies(), Err(ScribeRefused::NoParchment));
    give(&mut carried, parchment(50, 3));
    assert_eq!(carried.scroll_supplies(), Err(ScribeRefused::NoInk));
    for item in [ink(9, 4), ink(3, 5), ink(0, 6)] {
        give(&mut carried, item);
    }
    let supplies = carried.scroll_supplies().unwrap();
    // An empty bottle doesn't count.
    assert_eq!(supplies.parchment, Id::for_test(1));
    assert_eq!(supplies.ink, Id::for_test(5));
}

#[test]
fn a_bottle_of_ink_writes_its_scrolls_then_is_empty() {
    assert_eq!(ink_after(INK_SCROLLS), Some(Liquid::Ink(INK_SCROLLS - 1)));
    assert_eq!(ink_after(2), Some(Liquid::Ink(1)));
    assert_eq!(ink_after(1), None);
    assert_eq!(ink(1, 1).ink_left(), Some(1));
    assert_eq!(ink(0, 1).ink_left(), None);
}

#[test]
fn oak_galls_ground_and_extracted_make_ink() {
    let water = Liquid::Water(Water::Plain);
    let process = Process {
        source: None,
        steps: vec![
            AlchemyStep::Grind {
                dyes: vec![Dyestuff::OakGalls.dyeing()],
                dirty: false,
            },
            AlchemyStep::Retort {
                liquids: vec![water; 3],
                solid: None,
            },
        ],
        at_bench: false,
    };
    let made = plan(&process, AlchemySkills::default()).unwrap();
    assert!(
        matches!(made.product, Product::Ink { .. }),
        "{:?}",
        made.product
    );
}
