//! Sheaths, scabbards and frogs: rolling, fitting weapons, and hanging from
//! the belt beside its bag slots.

use super::*;
use crate::creature::{CreatureKind, Size};
use crate::id::Id;
use crate::item::{Holder, Inventory, Item, ItemKind, MoveRefused, Quality, Rotation, StackLimits};
use crate::item_form::{ItemForm, RollRequest, give_form_to};
use crate::rng::Seed;

pub(super) fn id(n: u128) -> Id {
    Id::for_test(n)
}

/// An item of this kind with its form rolled from `n`.
pub(super) fn rolled(n: u128, kind: ItemKind) -> Item {
    let mut item = Item::new(id(n), kind);
    item.quality = Some(Quality::Common);
    let seed = Seed::new(n as u64 * 7919);
    give_form_to(
        &mut item,
        None,
        seed,
        &RollRequest::NONE,
        &mut crate::id::stand_ins(),
    )
    .expect("rolls");
    item
}

fn form(item: &Item) -> SheathForm {
    match &item.form {
        Some(ItemForm::Sheath(form)) => *form,
        other => panic!("not a sheath: {other:?}"),
    }
}

#[test]
fn every_holder_rolls_a_length_it_is_made_in_and_a_name() {
    for hanger in Hanger::ALL {
        for n in 1..40 {
            let item = rolled(n, hanger.kind());
            let form = form(&item);
            assert_eq!(form.hanger, hanger);
            assert!(hanger.lengths().any(|length| length == form.length));
            assert!(form.grams() > 0);
            assert!(item.name().ends_with(hanger.noun()) || item.name().ends_with("Hanger"));
            if hanger == Hanger::Frog {
                assert_eq!(form.wood, None, "a frog has no core");
                assert_eq!(form.shape().size(), 1);
            }
        }
    }
}

#[test]
fn names_say_what_it_is_made_of() {
    let mut form = SheathForm {
        hanger: Hanger::Scabbard,
        length: 900,
        leather: crate::material::Material::Leather,
        wood: None,
        fittings: None,
    };
    assert_eq!(form.name(), "Leather Scabbard");
    form.wood = Some(crate::material::Material::Poplar);
    assert_eq!(form.name(), "Wooden Scabbard");
    form.fittings = Some(crate::material::Material::Brass);
    assert_eq!(form.name(), "Brass-fitted Scabbard");
    form.hanger = Hanger::Frog;
    assert_eq!(form.name(), "Brass Hanger");
    assert_eq!(form.shape().size(), 1);
}

#[test]
fn every_weapon_one_takes_gets_one_made_to_fit() {
    let kinds = [
        ItemKind::Knife,
        ItemKind::Dagger,
        ItemKind::ShortSword,
        ItemKind::Sword,
        ItemKind::Longsword,
        ItemKind::Axe,
        ItemKind::Mace,
        ItemKind::Hammer,
    ];
    for kind in kinds {
        let mut fitted = 0;
        for n in 1..60 {
            let weapon = rolled(n, kind);
            let mut rng = Seed::new(n as u64).rng();
            let Some(sheath) = sheath_for(&mut rng, &weapon, Quality::Common) else {
                continue;
            };
            fitted += 1;
            assert!(fits(&sheath, &weapon), "{kind:?} {n}");
            let longer = SheathForm {
                length: sheath.length * 2,
                ..sheath
            };
            if sheath.hanger != Hanger::Frog {
                assert!(!fits(&longer, &weapon), "rattles in one far too long");
            }
            let shorter = SheathForm {
                length: sheath.length.saturating_sub(300).max(1),
                ..sheath
            };
            assert!(!fits(&shorter, &weapon), "too long for a short one");
        }
        assert!(fitted > 10, "{kind:?}: only {fitted} fit one");
    }
}

#[test]
fn no_holder_takes_a_two_handed_weapon_or_another_kind() {
    for n in 1..60 {
        for kind in [
            ItemKind::Spear,
            ItemKind::Polearm,
            ItemKind::Bow,
            ItemKind::Club,
        ] {
            let weapon = rolled(n, kind);
            let mut rng = Seed::new(n as u64).rng();
            assert_eq!(sheath_for(&mut rng, &weapon, Quality::Common), None);
        }
        let sword = rolled(n, ItemKind::Longsword);
        if let Some(ItemForm::Blade(blade)) = &sword.form
            && blade.hands == crate::blade::Hands::Two
        {
            let mut rng = Seed::new(n as u64).rng();
            assert_eq!(sheath_for(&mut rng, &sword, Quality::Common), None);
        }
    }
}

/// A human with a 6 × 6 grid, carrying these with ids from 1.
pub(super) fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory {
        creature: CreatureKind::Human,
        size: (6, 6),
        ..Inventory::default()
    };
    for item in items {
        inventory
            .give(item, StackLimits::NONE, &mut crate::id::stand_ins())
            .expect("room");
    }
    inventory
}

/// A sword (2) and a sheath made for it (3), with a Common belt (1).
pub(super) fn belt_sword_and_scabbard() -> Inventory {
    let mut sword = rolled(2, ItemKind::Sword);
    let mut n = 2;
    while sheath_for(&mut Seed::new(1).rng(), &sword, Quality::Common).is_none() {
        n += 100;
        sword = rolled(n, ItemKind::Sword);
        sword.id = id(2);
    }
    let made = sheath_for(&mut Seed::new(1).rng(), &sword, Quality::Common).unwrap();
    let mut scabbard = Item::new(id(3), ItemKind::Scabbard);
    scabbard.form = Some(ItemForm::Sheath(made));
    let mut belt = Item::new(id(1), ItemKind::Belt);
    belt.quality = Some(Quality::Common);
    let mut inventory = carrying(vec![belt, sword, scabbard]);
    inventory.wear(id(1)).expect("a belt");
    inventory
}

#[test]
fn a_scabbard_takes_one_sword_that_fits() {
    let mut inventory = belt_sword_and_scabbard();
    let inside = Holder::Inside(id(3));
    // A dagger never goes in a scabbard.
    let mut dagger = rolled(5, ItemKind::Dagger);
    dagger.id = id(5);
    let mut with_dagger = inventory.clone();
    with_dagger
        .give(dagger, StackLimits::NONE, &mut crate::id::stand_ins())
        .expect("room");
    assert_eq!(
        with_dagger.move_item(id(5), inside, 0, 0, Rotation::None),
        Err(MoveRefused::NotTaken)
    );
    assert_eq!(
        inventory.move_item(id(2), inside, 0, 0, Rotation::None),
        Ok(())
    );
    let mut other = rolled(4, ItemKind::Sword);
    other.id = id(4);
    inventory
        .give(other, StackLimits::NONE, &mut crate::id::stand_ins())
        .expect("room");
    assert!(matches!(
        inventory.move_item(id(4), inside, 1, 0, Rotation::None),
        Err(MoveRefused::TooMany | MoveRefused::NotTaken)
    ));
}

#[test]
fn a_weapon_made_for_another_size_does_not_fit() {
    let mut inventory = belt_sword_and_scabbard();
    let at = inventory
        .items
        .iter()
        .position(|placed| placed.item.id == id(2));
    inventory.items[at.unwrap()].item.made.size = Size::Large;
    assert_eq!(
        inventory.move_item(id(2), Holder::Inside(id(3)), 0, 0, Rotation::None),
        Err(MoveRefused::NotTaken)
    );
}

#[test]
fn two_hang_from_a_belt_beside_its_bag_slots_but_not_three() {
    let mut inventory = belt_sword_and_scabbard();
    for n in [4, 5] {
        let mut sheath = rolled(n, ItemKind::Sheath);
        sheath.id = id(n);
        inventory
            .give(sheath, StackLimits::NONE, &mut crate::id::stand_ins())
            .expect("room");
    }
    let mut pouch = Item::new(id(6), ItemKind::Pouch);
    pouch.quality = Some(Quality::Common);
    inventory
        .give(pouch, StackLimits::NONE, &mut crate::id::stand_ins())
        .expect("room");
    assert_eq!(inventory.bag_slot_count(), 1);
    assert_eq!(inventory.tie_bag(id(6), 0), Ok(()), "the pouch in its slot");
    // The scabbard with its sword in it, and a sheath alike as another.
    inventory
        .move_item(id(2), Holder::Inside(id(3)), 0, 0, Rotation::None)
        .unwrap();
    assert_eq!(inventory.tie_bag(id(3), 0), Ok(()));
    assert_eq!(inventory.tie_bag(id(4), 1), Ok(()));
    assert_eq!(inventory.tied_in(true).count(), 2);
    assert_eq!(inventory.tied_in(false).count(), 1, "the pouch still tied");
    assert_eq!(inventory.tie_bag(id(5), 2), Err(MoveRefused::NoSlot));
    // On a filled place it swaps, the old one back in the grid.
    assert_eq!(inventory.tie_bag(id(5), 1), Ok(()));
    assert!(!inventory.is_tied(id(4)) && inventory.is_tied(id(5)));
    // The belt can't come off while anything hangs from it.
    assert_eq!(inventory.check_lift(id(1)), Err(MoveRefused::BeltInUse));
    // And they are drawn hanging there.
    assert_eq!(
        (inventory.shown().iter())
            .filter(|look| matches!(look.form, ItemForm::Sheath(_)))
            .count(),
        2
    );
}

#[test]
fn nothing_hangs_without_a_belt() {
    let mut inventory = carrying(vec![rolled(1, ItemKind::Sheath)]);
    assert_eq!(inventory.tie_bag(id(1), 0), Err(MoveRefused::NoSlot));
}
