use super::unchanged;
use crate::cask::{CaskForm, CaskSize};
use crate::id::Id;
use crate::item::{Item, ItemKind, Placed, Rotation};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::potion::{Liquid, Water};
use crate::vessel::{VesselForm, VesselKind};

fn sword(n: u128) -> Item {
    Item::new(Id::for_test(n), ItemKind::Sword)
}

fn bag_of(items: &[Item], turned: bool) -> Item {
    let mut bag = Item::new(Id::for_test(50), ItemKind::Backpack);
    bag.contents = (items.iter().zip(0..))
        .map(|(item, n)| Placed {
            item: item.clone(),
            x: if turned { 5 - n } else { n },
            y: 0,
            rotation: Rotation::None,
        })
        .collect();
    if turned {
        bag.contents.reverse();
    }
    bag
}

#[test]
fn what_is_in_a_bag_counts_but_not_where() {
    let full = bag_of(&[sword(1), sword(2)], false);
    assert!(unchanged(&full, &full));
    assert!(unchanged(&full, &bag_of(&[sword(1), sword(2)], true)));
    assert!(!unchanged(&full, &bag_of(&[sword(1)], false)));
    assert!(!unchanged(&full, &bag_of(&[sword(1), sword(3)], false)));
    let outer = |inner: Item| {
        let mut bag = bag_of(&[inner], false);
        bag.id = Id::for_test(51);
        bag
    };
    let emptied = outer(bag_of(&[], false));
    assert!(!unchanged(&outer(full), &emptied), "nor deeper down");
}

#[test]
fn how_many_there_are_and_what_is_above_count() {
    let coins = |count| Item {
        count,
        ..Item::new(Id::for_test(1), ItemKind::GoldCoin)
    };
    assert!(!unchanged(&coins(40), &coins(39)));
    let mut stacked = sword(1);
    stacked.above.push(sword(2));
    assert!(!unchanged(&stacked, &sword(1)));
}

#[test]
fn what_a_vessel_holds_counts() {
    let of = |form: VesselForm| Item {
        form: Some(ItemForm::Vessel(form)),
        ..Item::new(Id::for_test(1), ItemKind::Vessel)
    };
    let empty = VesselForm::new(VesselKind::Jug);
    let full = empty.clone().full_of(Liquid::Water(Water::Plain));
    let mut sipped = full.clone();
    sipped.ml -= 100;
    assert!(unchanged(&of(full.clone()), &of(full.clone())));
    assert!(!unchanged(&of(full.clone()), &of(sipped)));
    assert!(!unchanged(&of(full), &of(empty)));
}

#[test]
fn time_passing_and_a_little_wear_do_not() {
    let mut then = sword(1);
    then.condition.now = 9_950;
    let mut now = then.clone();
    now.condition.now = 9_901;
    assert!(unchanged(&then, &now));
    now.condition.now = 4_000;
    assert!(!unchanged(&then, &now), "half of it does");
    let mut cask = CaskForm::new(CaskSize::Pin, Material::Oak);
    let of = |cask: &CaskForm| Item {
        form: Some(ItemForm::Cask(cask.clone())),
        ..Item::new(Id::for_test(1), ItemKind::Cask)
    };
    let then = of(&cask);
    cask.opened = !cask.opened;
    assert!(!unchanged(&then, &of(&cask)), "opened");
}
