//! Shields slung on the back (shields plan PR 6): where they go, what they
//! defend from behind and what they cost.

use super::*;
use crate::blade::Hands;
use crate::bonus::{Stat, item_bonuses};
use crate::creature::{CreatureKind, Layer, Location, Size};
use crate::hit_location::Sector;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{ItemForm, ItemOrder, make_item};
use crate::rng::Seed;
use crate::sheet::Attributes;
use crate::shield::{Family, roll_shield};
use crate::skill::{SkillId, Skills};
use crate::wear::{WearAt, WearRefused};

/// An item of this kind, rolled for a human, with id `n`.
fn item(kind: ItemKind, n: u128) -> Item {
    let order = ItemOrder::plain(kind, Quality::Common);
    let mut new_id = || Id::for_test(1000 + n);
    make_item(
        &order,
        CreatureKind::Human,
        Id::for_test(n),
        Seed::new(n as u64),
        None,
        &mut new_id,
    )
}

/// A shield of this family, with id `n`.
fn shield(family: Family, n: u128) -> Item {
    let mut shield = item(ItemKind::Shield, n);
    let mut rng = Seed::new(n as u64).rng();
    let form = roll_shield(&mut rng, family, Size::Medium, None).unwrap();
    shield.form = Some(ItemForm::Shield(Box::new(form)));
    shield
}

fn two_handed_sword(n: u128) -> Item {
    let mut sword = item(ItemKind::Sword, n);
    if let Some(ItemForm::Blade(form)) = &mut sword.form {
        form.hands = Hands::Two;
    }
    sword
}

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory {
        creature: CreatureKind::Human,
        size: (40, 40),
        ..Inventory::default()
    };
    for item in items {
        inventory
            .give(item, StackLimits::NONE, &mut crate::id::stand_ins())
            .expect("room");
    }
    inventory
}

fn sling(inventory: &mut Inventory, n: u128) -> Result<(), WearRefused> {
    let id = Id::for_test(n);
    (inventory.wear_swapping_at(id, WearAt::Back, false, StackLimits::NONE)).map(|_| ())
}

fn hold(inventory: &mut Inventory, n: u128) -> Result<(), WearRefused> {
    let id = Id::for_test(n);
    (inventory.wear_swapping(id, false, StackLimits::NONE)).map(|_| ())
}

#[test]
fn round_kite_and_tower_shields_sling_but_not_bucklers() {
    let mut inventory = carrying(vec![shield(Family::Buckler, 1), shield(Family::Kite, 2)]);
    assert_eq!(sling(&mut inventory, 1), Err(WearRefused::NotOnBack));
    sling(&mut inventory, 2).unwrap();
    let slung = inventory.worn.iter().find(|item| item.is_slung()).unwrap();
    assert_eq!(slung.worn_locations(), vec![Location::Back]);
    assert_eq!(slung.worn_layer(), Some(Layer::Over));
    assert!(!slung.is_held());
}

#[test]
fn a_slung_shield_hangs_over_a_pack_and_leaves_the_hands_free() {
    let items = vec![
        item(ItemKind::Backpack, 1),
        shield(Family::Round, 2),
        shield(Family::Tower, 3),
        two_handed_sword(4),
    ];
    let mut inventory = carrying(items);
    inventory.wear(Id::for_test(1)).unwrap();
    sling(&mut inventory, 2).unwrap();
    // The pack stays worn and isn't covered by it.
    assert!(inventory.is_worn(Id::for_test(1)));
    assert_eq!(inventory.covered_by(Id::for_test(1)), None);
    // A two-handed weapon goes in the hands with a shield slung.
    hold(&mut inventory, 4).unwrap();
    let wielded = Wielded::of(&inventory);
    assert!(wielded.shield.is_none());
    assert_eq!(wielded.slung.map(|slung| slung.id), Some(Id::for_test(2)));
    // One held and one slung: the sword makes way for the held shield.
    hold(&mut inventory, 3).unwrap();
    let wielded = Wielded::of(&inventory);
    assert_eq!(wielded.shield.map(|held| held.id), Some(Id::for_test(3)));
    assert!(wielded.slung.is_some());
    // A second slung shield takes the first's place.
    sling(&mut inventory, 3).unwrap();
    assert!(!inventory.is_worn(Id::for_test(2)));
    let carried = inventory.find(Id::for_test(2)).unwrap();
    assert!(!carried.is_slung(), "taken off, it is no longer slung");
}

#[test]
fn a_worn_shield_moves_between_the_hand_and_the_back() {
    let mut inventory = carrying(vec![shield(Family::Kite, 1)]);
    hold(&mut inventory, 1).unwrap();
    assert_eq!(hold(&mut inventory, 1), Err(WearRefused::AlreadyWorn));
    sling(&mut inventory, 1).unwrap();
    assert!(Wielded::of(&inventory).slung.is_some());
    hold(&mut inventory, 1).unwrap();
    let wielded = Wielded::of(&inventory);
    assert!(wielded.shield.is_some() && wielded.slung.is_none());
}

#[test]
fn a_slung_shield_slows_and_hampers_by_its_size() {
    let mut inventory = carrying(vec![shield(Family::Tower, 1)]);
    sling(&mut inventory, 1).unwrap();
    let bonuses = item_bonuses(&inventory.worn[0]);
    let amount = |stat| {
        (bonuses.iter())
            .find(|bonus| bonus.stat == stat)
            .map(|bonus| bonus.amount)
    };
    let move_cost = amount(Stat::MoveCost).expect("slower");
    let agility = amount(Stat::Attribute(crate::sheet::Attribute::Agility)).expect("hampered");
    assert!(matches!(move_cost, crate::bonus::Amount::Percent(n) if n > 0));
    assert!(matches!(agility, crate::bonus::Amount::Percent(n) if n < 0));
    // Held, it costs nothing of these.
    hold(&mut inventory, 1).unwrap();
    assert!(item_bonuses(&inventory.worn[0]).is_empty());
}

/// A human with every Defence skill at 60%.
fn skilled() -> Skills {
    let mut skills = Skills::default();
    for family in Family::ALL {
        skills.set_percent(family.skill().unwrap(), 60);
    }
    skills
}

fn fighter<'a>(
    attributes: &'a Attributes,
    skills: &'a Skills,
    inventory: &Inventory,
) -> Fighter<'a> {
    Fighter {
        form: None,
        kind: CreatureKind::Human,
        attributes,
        skills: Some(skills),
        raised: crate::bonus::Raised::default(),
        wielded: Wielded::of(inventory),
        guard: Guard::NONE,
        worn: &[],
    }
}

#[test]
fn from_behind_a_slung_shield_defends_at_half_and_less_elsewhere() {
    let attributes = Attributes::all(100);
    let skills = skilled();
    let bare = fighter(&attributes, &skills, &carrying(Vec::new()));
    let mut held = carrying(vec![shield(Family::Kite, 1)]);
    hold(&mut held, 1).unwrap();
    let mut slung = carrying(vec![shield(Family::Kite, 1)]);
    sling(&mut slung, 1).unwrap();
    let (held, slung) = (
        fighter(&attributes, &skills, &held),
        fighter(&attributes, &skills, &slung),
    );
    let by = &Weapon::UNARMED;
    let rear = slung.block(Sector::Rear, by);
    assert_eq!(rear.shield, Some(Family::Kite));
    let front = held.block(Sector::Front, by).power;
    assert_eq!(rear.power, front / 2);
    // In the way from the front.
    assert!(slung.block(Sector::Front, by).power < bare.block(Sector::Front, by).power);
    assert!(slung.slung_loss(Sector::Front) < 1000);
    assert_eq!(slung.slung_loss(Sector::Rear), 1000);
    // A shot from behind meets it, from in front never.
    let shot = Shot {
        harm: 5000,
        split: Split::new(0, 1000, 0),
        skill: SkillId::find("combat/ranged/bow/longbow"),
        fire: 0,
        hardness: 100,
    };
    let chance = |sector| slung.shot_block_chance(&shot, &bare, sector, false);
    assert_eq!(chance(Sector::Rear).1, Some(Family::Kite));
    assert!(chance(Sector::Rear).0 > 0);
    assert_eq!(chance(Sector::Front), (0, None));
}
