use super::*;
use crate::id::Id;
use crate::item::ItemKind;
use crate::item_form::ItemForm;
use crate::potion::{Liquid, Water};
use crate::pour::pour;
use crate::vessel::{VesselForm, VesselKind};

fn thing(id: u128, own: bool) -> Item {
    let mut item = Item::new(Id::for_test(id), ItemKind::Bread);
    item.inn.own = own;
    item
}

fn tankard(id: u128, full: bool) -> Item {
    let form = VesselForm::new(VesselKind::Tankard);
    let form = match full {
        true => form.full_of(Liquid::Water(Water::Plain)),
        false => form,
    };
    Item {
        form: Some(ItemForm::Vessel(form)),
        ..Item::new(Id::for_test(id), ItemKind::Vessel)
    }
}

#[test]
fn the_inns_own_goes_and_the_rest_stays() {
    assert!(thing(1, true).without_inns().is_none());
    assert_eq!(thing(1, false).without_inns(), Some(thing(1, false)));
    let mut bag = thing(1, false);
    bag.contents = [(2, true), (3, false)]
        .map(|(id, own)| Placed {
            item: thing(id, own),
            x: 0,
            y: 0,
            rotation: Default::default(),
        })
        .into();
    assert!(bag.holds_inns());
    let bag = bag.without_inns().expect("the bag stays");
    let left: Vec<Id> = bag.contents.iter().map(|placed| placed.item.id).collect();
    assert_eq!(left, [Id::for_test(3)]);
}

#[test]
fn an_inns_drink_goes_from_ones_own_tankard() {
    let mut from = tankard(1, true);
    from.make_inns();
    let poured = pour(&from, &tankard(2, false), true).expect("pours");
    assert!(poured.into.inn.drink && !poured.into.inn.own);
    assert!(poured.from.inn.own && !poured.from.inn.drink, "emptied");
    let left = poured.into.without_inns().expect("the tankard stays");
    assert_eq!(left, tankard(2, false));
}

#[test]
fn ones_own_drink_topped_up_with_the_inns_is_the_inns() {
    let half = |id, inns: bool| {
        let form = VesselForm::new(VesselKind::Tankard);
        let form = form.holding(Some(Liquid::Water(Water::Plain)), 100);
        let mut item = tankard(id, false);
        item.form = Some(ItemForm::Vessel(form));
        item.inn.drink = inns;
        item
    };
    let into = |from, into| pour(&from, &into, true).expect("pours").into.inn.drink;
    assert!(into(half(1, true), half(2, false)));
    assert!(into(half(1, false), half(2, true)));
    assert!(!into(half(1, false), half(2, false)));
}

#[test]
fn a_deposit_is_paid_for_an_empty_vessel_bought_there() {
    let bought = |full| {
        let mut item = tankard(1, full);
        item.inn.deposit = Some(90);
        item
    };
    assert_eq!(bought(false).deposit_back(), Some(90));
    assert_eq!(bought(true).deposit_back(), None, "not empty");
    assert_eq!(tankard(1, false).deposit_back(), None, "not bought there");
    let mut two = bought(false);
    two.above.push(bought(false));
    assert_eq!(two.deposit_back(), Some(180));
    two.above.push(tankard(3, false));
    assert_eq!(two.deposit_back(), None, "one wasn't");
}

#[test]
fn all_that_is_carried_is_looked_through() {
    let mut inventory = Inventory {
        worn: vec![thing(1, true), thing(2, false)],
        bin: Some(thing(3, true)),
        ..Inventory::default()
    };
    assert!(inventory.strip_inns());
    assert_eq!((inventory.worn.len(), &inventory.bin), (1, &None));
    assert!(!inventory.strip_inns(), "nothing left to take");
}
