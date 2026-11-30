//! Poison coatings: what takes one, coating with a paste, hits and wounds.

use super::*;
use crate::alchemy::{Form, new_mixture};
use crate::bonus::{Source, Stat as BonusStat};
use crate::combat::DamageType;
use crate::herb::Stat;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::give_form;
use crate::potion::{Contents, Dose};
use crate::ranged::SHEAF;
use crate::sheet::Attribute;
use crate::vitals::{Points, Vital};

fn made(kind: ItemKind, id: u128, count: u32) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    give_form(&mut item, None, &mut stand_ins());
    item.count = count;
    item
}

fn dose(stat: Stat, step: i16) -> Dose {
    Dose { stat, step }
}

fn paste(doses: &[Dose], count: u32) -> Item {
    let contents = Contents::new(doses.to_vec());
    new_mixture(
        Form::Paste,
        contents,
        Quality::Common,
        count,
        Id::for_test(90),
    )
}

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    for item in items {
        (inventory.give(item, StackLimits::default(), &mut stand_ins())).expect("room");
    }
    inventory
}

fn poison() -> Vec<Dose> {
    vec![
        dose(Stat::Health, -4),
        dose(Stat::Strength, -3),
        dose(Stat::Agility, 2),
    ]
}

#[test]
fn edges_and_points_take_a_coating_and_blunt_things_never() {
    assert!(coatable(&made(ItemKind::Sword, 1, 1)));
    assert!(coatable(&made(ItemKind::Dagger, 1, 1)));
    assert!(coatable(&made(ItemKind::BlowgunDart, 1, 10)));
    assert!(coatable(&made(ItemKind::ThrowingDart, 1, 1)));
    assert!(!coatable(&made(ItemKind::Bow, 1, 1)));
    assert!(!coatable(&made(ItemKind::SlingShot, 1, 10)));
    assert!(!coatable(&made(ItemKind::Bolas, 1, 1)));
    assert!(!coatable(&made(ItemKind::Fruit, 1, 1)));
}

#[test]
fn one_paste_covers_a_weapon_a_sheaf_or_a_handful() {
    assert_eq!(pieces_a_coating(&made(ItemKind::Sword, 1, 1)), 1);
    assert_eq!(pieces_a_coating(&made(ItemKind::Arrow, 1, 5)), SHEAF);
    let mut darts = made(ItemKind::ThrowingDart, 1, 1);
    darts.above.push(made(ItemKind::ThrowingDart, 2, 1));
    assert_eq!(pieces_a_coating(&darts), HANDFUL);
}

#[test]
fn only_a_pastes_harmful_doses_coat() {
    let (contents, quality) = poison_of(&paste(&poison(), 1)).expect("a poison");
    assert_eq!(contents.doses().len(), 2);
    assert!(contents.doses().iter().all(|dose| dose.step < 0));
    assert_eq!(quality, Quality::Common);
    let kind = paste(&[dose(Stat::Strength, 3)], 1);
    assert_eq!(poison_of(&kind), Err(CoatRefused::NotPoison));
    assert_eq!(
        poison_of(&made(ItemKind::Sword, 1, 1)),
        Err(CoatRefused::NotPaste)
    );
}

#[test]
fn coating_uses_one_paste_and_covers_every_piece() {
    let arrows = made(ItemKind::Arrow, 1, SHEAF);
    let mut inventory = carrying(vec![paste(&poison(), 2), arrows]);
    let coated = inventory.coat(Id::for_test(90), Id::for_test(1), &mut stand_ins());
    let coated = coated.expect("coated");
    assert_eq!(coated.coating.hits, AMMO_HITS);
    let arrows = inventory.find(Id::for_test(1)).expect("carried");
    assert_eq!(arrows.coating(), Some(&coated.coating));
    assert_eq!(inventory.find(Id::for_test(90)).map(Item::count), Some(1));
}

#[test]
fn a_blade_lasts_several_hits_and_too_many_pieces_are_refused() {
    let inventory = carrying(vec![paste(&poison(), 1), made(ItemKind::Sword, 1, 1)]);
    let coated = inventory.check_coat(Id::for_test(90), Id::for_test(1));
    assert_eq!(coated.map(|c| c.coating.hits), Ok(WEAPON_HITS));
    let arrows = made(ItemKind::Arrow, 2, SHEAF + 1);
    let inventory = carrying(vec![paste(&poison(), 1), arrows]);
    let refused = inventory.check_coat(Id::for_test(90), Id::for_test(2));
    assert_eq!(refused, Err(CoatRefused::TooMany));
    let inventory = carrying(vec![paste(&poison(), 1), made(ItemKind::Bow, 3, 1)]);
    let refused = inventory.check_coat(Id::for_test(90), Id::for_test(3));
    assert_eq!(refused, Err(CoatRefused::NotCoatable));
}

#[test]
fn each_hit_wipes_some_off_until_none_is_left() {
    let mut sword = made(ItemKind::Sword, 1, 1);
    sword.coating = Some(Coating {
        contents: Contents::new([dose(Stat::Health, -2)]),
        quality: Quality::Common,
        hits: 2,
    });
    assert_eq!(sword.spend_coating().map(|c| c.hits), Some(2));
    assert_eq!(sword.coating().map(|c| c.hits), Some(1));
    assert!(sword.spend_coating().is_some());
    assert_eq!(sword.coating(), None);
    assert_eq!(sword.spend_coating(), None);
}

#[test]
fn only_a_cut_or_stab_that_harms_lets_it_in() {
    assert!(enters(Some(DamageType::Cut), Points(1)));
    assert!(enters(Some(DamageType::Stab), Points(1)));
    assert!(enters(None, Points(1)));
    assert!(!enters(Some(DamageType::Blunt), Points(500)));
    assert!(!enters(Some(DamageType::Stab), Points::ZERO));
}

#[test]
fn a_wound_drains_and_weakens() {
    let (contents, quality) = poison_of(&paste(&poison(), 1)).expect("a poison");
    let coating = Coating {
        contents,
        quality,
        hits: 1,
    };
    let effects = wound(&coating, 100);
    assert_eq!(effects.len(), 2);
    let drain = &effects[0];
    assert_eq!(drain.source, Source::Coated(Wound::Draining));
    // 4 steps × 5 points over 10 s: 2 points a second.
    assert_eq!(drain.bonuses[0].stat, BonusStat::Drain(Vital::Health));
    assert_eq!(drain.bonuses[0].amount, crate::bonus::Amount::Flat(2000));
    let weak = &effects[1];
    assert_eq!(weak.source, Source::Coated(Wound::Weakening));
    let strength = BonusStat::Attribute(Attribute::Strength);
    assert_eq!(weak.bonuses[0].stat, strength);
    assert_eq!(weak.bonuses[0].amount, crate::bonus::Amount::Flat(-3000));
    assert!(weak.end > drain.end);
}
