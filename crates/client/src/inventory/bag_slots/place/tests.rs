use shared::creature::CreatureKind;
use shared::item::{Inventory, Item, ItemKind, MoveRefused, Quality, StackLimits};

use super::super::MOST_SLOTS;
use super::*;

fn id(n: u128) -> Id {
    Id::for_test(n)
}

/// A human wearing a belt of this quality (id 1), or none, carrying these
/// from id 2.
fn carrying(belt: Option<Option<Quality>>, things: &[(ItemKind, Quality)]) -> Inventory {
    let mut inventory = Inventory {
        creature: CreatureKind::Human,
        size: (8, 6),
        ..Inventory::default()
    };
    let stand_ins = &mut shared::id::stand_ins();
    if let Some(quality) = belt {
        let mut item = Item::new(id(1), ItemKind::Belt);
        item.quality = quality;
        inventory.give(item, StackLimits::NONE, stand_ins).unwrap();
        inventory.wear(id(1)).unwrap();
    }
    for (index, &(kind, quality)) in things.iter().enumerate() {
        let mut item = Item::new(id(index as u128 + 2), kind);
        item.quality = Some(quality);
        inventory.give(item, StackLimits::NONE, stand_ins).unwrap();
    }
    inventory
}

#[test]
fn the_first_free_slot() {
    let inventory = carrying(Some(None), &[(ItemKind::Pouch, Quality::Common)]);
    assert_eq!(belt_place(&inventory, id(2)), Ok(0));
}

#[test]
fn no_belt_no_slot() {
    let inventory = carrying(None, &[(ItemKind::Pouch, Quality::Common)]);
    assert_eq!(belt_place(&inventory, id(2)), Err(MoveRefused::NoSlot));
    assert_eq!(belt_refusal(&inventory, id(2)), Some(MoveRefused::NoSlot));
}

#[test]
fn a_better_pouch_takes_the_worst_ones_place() {
    // A Common belt has one slot.
    let pouch = |quality| (ItemKind::Pouch, quality);
    let things = [
        pouch(Quality::Common),
        pouch(Quality::Rare),
        pouch(Quality::Poor),
    ];
    let mut inventory = carrying(Some(None), &things);
    inventory.tie_bag(id(2), 0).unwrap();
    assert_eq!(belt_place(&inventory, id(3)), Ok(0));
    assert_eq!(belt_place(&inventory, id(4)), Err(MoveRefused::NoSlot));
}

#[test]
fn only_a_better_keyring_replaces_the_one_tied() {
    // An Uncommon belt has two slots: the second stays free.
    let keyring = |quality| (ItemKind::Keyring, quality);
    let things = [
        keyring(Quality::Common),
        keyring(Quality::Rare),
        keyring(Quality::Poor),
    ];
    let mut inventory = carrying(Some(Some(Quality::Uncommon)), &things);
    inventory.tie_bag(id(2), 0).unwrap();
    assert_eq!(belt_place(&inventory, id(3)), Ok(0));
    assert_eq!(belt_place(&inventory, id(4)), Err(MoveRefused::HolderTied));
}

#[test]
fn a_sheath_hangs_in_a_weapons_place() {
    let inventory = carrying(Some(None), &[(ItemKind::Sheath, Quality::Common)]);
    assert_eq!(belt_place(&inventory, id(2)), Ok(MOST_SLOTS as u8));
}

#[test]
fn what_is_tied_or_no_belt_item_has_no_place() {
    let things = [
        (ItemKind::Pouch, Quality::Common),
        (ItemKind::Stone, Quality::Common),
    ];
    let mut inventory = carrying(Some(None), &things);
    inventory.tie_bag(id(2), 0).unwrap();
    assert_eq!(belt_place(&inventory, id(2)), Err(MoveRefused::NotForBelt));
    assert_eq!(belt_place(&inventory, id(3)), Err(MoveRefused::NotForBelt));
    assert_eq!(belt_refusal(&inventory, id(3)), None);
}
