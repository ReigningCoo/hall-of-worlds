//! A bottle's own quality, apart from what is in it (owner, 2026-12-24).

use super::*;
use crate::brewing::brewed_into;
use crate::herb::Stat;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::ItemForm;
use crate::value::each;

fn bottle(id: u128, own: Quality, liquid: Option<Liquid>) -> Item {
    let mut item = Item::new(Id::for_test(id), ItemKind::Bottle);
    let form = BottleForm {
        quality: own,
        ..BottleForm::new(None, 0)
    };
    item.form = Some(ItemForm::Bottle(form));
    item.refill_bottle(liquid);
    item
}

fn strength() -> Contents {
    Contents::new([Dose {
        stat: Stat::Strength,
        step: 5,
    }])
}

#[test]
fn it_is_kept_through_filling_and_emptying() {
    let empty = bottle(1, Quality::Rare, None);
    assert_eq!(empty.quality, Some(Quality::Rare));
    let mut potion = brewed_into(empty.clone(), Some(strength()));
    potion.quality = Some(Quality::Poor);
    assert_eq!(potion.bottle().unwrap().quality, Quality::Rare);
    potion.condition.now /= 2;
    potion.refill_bottle(None);
    assert_eq!(potion, empty, "fresh glass again, as good as it was");
}

#[test]
fn it_is_worth_the_same_whatever_is_in_it() {
    let potion = |own, made| {
        let mut item = bottle(1, own, Some(Liquid::Potion(strength())));
        item.quality = Some(made);
        each(&item)
    };
    let glass = |own| each(&bottle(1, own, None));
    use Quality::{Common, Legendary, Poor};
    assert_eq!(glass(Legendary), glass(Common) * 16);
    // The potion's worth goes by its own quality, the glass's by its own.
    assert_eq!(
        potion(Common, Legendary) - glass(Common),
        potion(Legendary, Legendary) - glass(Legendary)
    );
    assert_eq!(
        potion(Common, Legendary) - glass(Common),
        (potion(Common, Poor) - glass(Common)) * 32
    );
    let water = Liquid::Water(Water::Plain);
    let mut dear = bottle(1, Common, Some(water.clone()));
    dear.quality = Some(Legendary);
    assert_eq!(each(&dear), each(&bottle(1, Common, Some(water))));
}

#[test]
fn bottles_of_different_quality_stay_apart() {
    let (rare, poor) = (
        bottle(1, Quality::Rare, None),
        bottle(2, Quality::Poor, None),
    );
    assert!(!rare.looks_like(&poor));
    assert!(rare.looks_like(&bottle(3, Quality::Rare, None)));
}

#[test]
fn older_saves_load_as_common() {
    for liquid in [None, Some(Liquid::Potion(strength()))] {
        let mut item = bottle(1, Quality::Common, liquid);
        item.quality = Some(Quality::Rare);
        let text = ron::to_string(&item).unwrap();
        let old = text.replace(",quality:Common", "");
        assert_ne!(old, text);
        let loaded: Item = ron::from_str(&old).unwrap();
        assert_eq!(loaded.bottle().unwrap().quality, Quality::Common);
        // An empty one's quality is the bottle's; a potion keeps its own.
        let made = match loaded.is_potion() {
            true => Quality::Rare,
            false => Quality::Common,
        };
        assert_eq!(loaded.quality, Some(made));
    }
}

#[test]
fn it_crosses_in_messages() {
    let item = bottle(1, Quality::Epic, Some(Liquid::Alcohol));
    let bytes = postcard::to_allocvec(&item).unwrap();
    assert_eq!(postcard::from_bytes::<Item>(&bytes).unwrap(), item);
}
