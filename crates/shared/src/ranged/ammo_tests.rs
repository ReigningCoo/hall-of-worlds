//! Ammunition (ranged weapons plan PR 2): makes, names, damaged forms, Give
//! Item's asking, what each weapon shoots, holders and where a shot comes from.

use super::*;
use crate::creature::{CreatureKind, Size};
use crate::id::Id;
use crate::item::{Holder, Inventory, Item, ItemKind, Quality, Rotation, StackLimits};
use crate::item_form::{Field, ItemForm, Refused, RollRequest, give_form_to};
use crate::material::Material;
use crate::rng::Seed;

const AMMO_KINDS: [ItemKind; 6] = [
    ItemKind::Arrow,
    ItemKind::CrossbowBolt,
    ItemKind::SlingShot,
    ItemKind::BlowgunDart,
    ItemKind::ClayPellet,
    ItemKind::SpearThrowerDart,
];

fn id(n: u128) -> Id {
    Id::for_test(n)
}

fn given(kind: ItemKind, request: &RollRequest, seed: u64) -> Result<Item, Refused> {
    let mut item = Item::new(id(99), kind);
    give_form_to(&mut item, None, Seed::new(seed), request, &mut || id(98))?;
    Ok(item)
}

fn weapon(family: Family) -> RangedForm {
    let mut rng = Seed::new(4).rng();
    roll_ranged(&mut rng, family, Size::Medium, None).expect("one")
}

#[test]
fn every_ammunition_kind_rolls_its_own_ammunition_counted() {
    for kind in AMMO_KINDS {
        assert!(kind.is_ammo() && kind.def().counted, "{kind:?}");
        for seed in 0..20 {
            let item = given(kind, &RollRequest::NONE, seed).expect("rolls");
            let form = item.ammo().expect("a form");
            assert_eq!(form.make.ammo.kind(), kind);
            assert!(!form.make.damaged, "shops and gifts are whole");
            assert_eq!(form.make.head.is_some(), form.make.ammo.has_head());
            assert_eq!(form.shaft.is_some(), form.make.ammo.has_shaft());
            assert_eq!(item.shape(), form.shape());
        }
    }
}

#[test]
fn names_say_the_head_and_the_damage() {
    let make = |ammo, head, damaged| AmmoMake {
        ammo,
        head,
        damaged,
    };
    let bodkin = make(Ammo::Arrow, Some(Head::Bodkin), false);
    assert_eq!(bodkin.name(), "Bodkin Arrow");
    let broken = make(Ammo::Bolt, Some(Head::Fire), true);
    assert_eq!(broken.name(), "Broken Fire Bolt");
    let bullet = make(Ammo::LeadBullet, None, true);
    assert_eq!(bullet.name(), "Deformed Lead Bullet");
}

#[test]
fn damaged_ones_shoot_much_worse_and_stones_never_break() {
    let whole = AmmoForm {
        make: AmmoMake {
            ammo: Ammo::Arrow,
            head: Some(Head::Broadhead),
            damaged: false,
        },
        shaft: Some(Material::Ash),
    };
    let broken = whole.damage().expect("arrows break");
    assert!(broken.damage().is_none(), "only once");
    assert_eq!(broken.grams(), whole.grams().div_ceil(2));
    assert!(broken.shape().cells().count() < whole.shape().cells().count());
    assert!(broken.accuracy_percent() < 50 && broken.harm_percent() < 100);
    assert_eq!(whole.accuracy_percent(), 100);
    for ammo in [Ammo::SlingStone, Ammo::ClayShot, Ammo::ClayPellet] {
        assert!(AmmoMake::every(ammo).iter().all(|make| !make.damaged));
    }
    let bullet = AmmoMake::every(Ammo::LeadBullet);
    assert!(bullet.iter().any(|make| make.damaged));
}

#[test]
fn give_item_gets_the_make_and_shaft_asked_for_and_refuses_another_kinds() {
    let make = AmmoMake {
        ammo: Ammo::Arrow,
        head: Some(Head::FluFlu),
        damaged: true,
    };
    let request = RollRequest {
        ammo: Some(make),
        material: Some(Material::Bamboo),
        ..RollRequest::NONE
    };
    let item = given(ItemKind::Arrow, &request, 1).expect("made");
    let form = item.ammo().expect("a form");
    assert_eq!((form.make, form.shaft), (make, Some(Material::Bamboo)));
    assert_eq!(
        given(ItemKind::CrossbowBolt, &request, 1).err(),
        Some(Refused(Field::Ammo))
    );
    let lead = AmmoMake {
        ammo: Ammo::LeadBullet,
        head: None,
        damaged: false,
    };
    let shot = RollRequest {
        ammo: Some(lead),
        ..RollRequest::NONE
    };
    let item = given(ItemKind::SlingShot, &shot, 2).expect("made");
    assert_eq!(item.name(), "Lead Bullet");
    let choices = crate::item_form::choices(ItemKind::SlingShot, Quality::Common, &shot);
    assert!(choices.ammo.contains(&lead) && choices.materials.is_empty());
}

#[test]
fn a_sheaf_of_arrows_stacks_and_fits_a_quiver() {
    let mut arrows = given(ItemKind::Arrow, &RollRequest::NONE, 3).expect("made");
    arrows.count = SHEAF;
    assert!(StackLimits::default().most_of(&arrows) >= SHEAF);
    let quiver = ItemKind::Quiver.def().container.expect("a holder");
    assert!(quiver.holder && quiver.takes(ItemKind::Arrow));
    assert!(!quiver.takes(ItemKind::CrossbowBolt));
    assert!(
        quiver
            .max_total
            .is_some_and(|most| most >= arrows.total_weight())
    );
    let pouch = ItemKind::ShotPouch.def().container.expect("a holder");
    assert!(pouch.takes(ItemKind::SlingShot) && pouch.takes(ItemKind::BlowgunDart));
}

#[test]
fn each_weapon_shoots_its_own_ammunition() {
    let bow = weapon(Family::Bow);
    let arrows = given(ItemKind::Arrow, &RollRequest::NONE, 5).expect("made");
    let bolts = given(ItemKind::CrossbowBolt, &RollRequest::NONE, 5).expect("made");
    assert!(bow.takes(&arrows) && !bow.takes(&bolts));
    assert!(weapon(Family::Crossbow).takes(&bolts));
    assert!(weapon(Family::Dart).ammo().is_empty(), "thrown itself");
    let mut rng = Seed::new(1).rng();
    let bullets = roll_design(&mut rng, Design::BulletCrossbow, Size::Medium, None);
    assert!(bullets.expect("one").ammo().contains(&Ammo::LeadBullet));
}

/// A human wearing a Rare belt (1) with a quiver (2) tied, carrying a
/// sheaf of arrows (3) and a broken one (4) in the pack.
fn archer() -> Inventory {
    let mut inventory = Inventory {
        creature: CreatureKind::Human,
        size: (6, 4),
        ..Inventory::default()
    };
    let arrows = given(ItemKind::Arrow, &RollRequest::NONE, 6).expect("made");
    let mut broken = arrows.clone();
    broken.form = arrows.ammo().and_then(AmmoForm::damage).map(ItemForm::Ammo);
    let mut belt = Item::new(id(1), ItemKind::Belt);
    belt.quality = Some(Quality::Rare);
    let items = [
        belt,
        Item::new(id(2), ItemKind::Quiver),
        Item {
            id: id(3),
            count: SHEAF,
            ..arrows
        },
        Item {
            id: id(4),
            ..broken
        },
    ];
    for item in items {
        inventory
            .give(item, StackLimits::NONE, &mut crate::id::stand_ins())
            .expect("room");
    }
    inventory.wear(id(1)).unwrap();
    inventory.tie_bag(id(2), 0).unwrap();
    inventory
}

#[test]
fn a_shot_comes_from_the_quiver_first_and_whole_arrows_before_broken() {
    let mut inventory = archer();
    let bow = weapon(Family::Bow);
    assert_eq!(ammo_to_use(&inventory, &bow), Some((id(3), AmmoFrom::Pack)));
    let quiver = Holder::Inside(id(2));
    inventory
        .move_item(id(4), quiver, 0, 0, Rotation::None)
        .unwrap();
    assert_eq!(
        ammo_to_use(&inventory, &bow),
        Some((id(4), AmmoFrom::Belt)),
        "the quiver's, broken or not"
    );
    assert_eq!(ammo_to_use(&inventory, &weapon(Family::Crossbow)), None);
}

#[test]
fn stones_move_between_stacks_in_a_full_pouch() {
    let limits = StackLimits::default();
    let stone = given(ItemKind::SlingShot, &RollRequest::NONE, 2).expect("made");
    let inside = ItemKind::ShotPouch.def().container.expect("a holder");
    let room = inside.max_total.expect("a limit") / stone.total_weight();
    // Two stacks, together as heavy as the pouch holds: the first takes 5 more.
    let first = limits.most_of(&stone) - 5;
    let second = room - first;
    assert!(second > 5);
    let mut pouch = Item::new(id(1), ItemKind::ShotPouch);
    for (n, count) in [(2, first), (3, second)] {
        pouch.contents.push(crate::item::Placed {
            item: Item {
                id: id(n),
                count,
                ..stone.clone()
            },
            x: n as u8 - 2,
            y: 0,
            rotation: Rotation::None,
        });
    }
    let mut inventory = Inventory::default();
    let new_id = &mut crate::id::stand_ins();
    inventory.give(pouch, limits, new_id).expect("room");
    // From outside, not even one fits.
    let other = Item { id: id(9), ..stone };
    assert!(inventory.stack_room(&other, id(2), limits).is_err());
    assert_eq!(inventory.stack_onto(id(3), id(2), limits, new_id), Ok(5));
    let count = |n| inventory.find(id(n)).map(Item::count);
    assert_eq!((count(2), count(3)), (Some(first + 5), Some(second - 5)));
}
