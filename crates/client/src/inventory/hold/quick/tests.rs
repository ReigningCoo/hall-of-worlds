use shared::item::ItemKind;
use uuid::Uuid;

use super::*;

const LIMITS: StackLimits = StackLimits {
    grams_per_cell: 2000,
    most: 99,
};

fn id(n: u128) -> Id {
    Id(Uuid::from_u128(n))
}

/// These kinds in the inventory, in the first places they fit, ids from 1.
fn carrying(kinds: &[ItemKind]) -> Inventory {
    let mut inventory = Inventory::default();
    for (index, &kind) in kinds.iter().enumerate() {
        let item = Item::new(id(index as u128 + 1), kind);
        inventory
            .give(item, StackLimits::NONE, &mut shared::id::stand_ins())
            .expect("room");
    }
    inventory
}

#[test]
fn from_the_ground_onto_a_stack_first() {
    let inventory = carrying(&[ItemKind::Stone, ItemKind::CopperCoin]);
    let coin = Item::new(id(9), ItemKind::CopperCoin);
    let from = QuickFrom::Ground(Box::new(coin));
    let (held, aim) = quick_target(&inventory, &from, &[], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    assert_eq!(held.id, id(9));
    assert_eq!(
        aim,
        Target::Stack {
            onto: id(2),
            allowed: true
        }
    );
}

#[test]
fn from_the_ground_to_the_first_free_place() {
    let inventory = carrying(&[ItemKind::Stone]);
    let ring = Item::new(id(9), ItemKind::Ring);
    let from = QuickFrom::Ground(Box::new(ring.clone()));
    let (held, aim) = quick_target(&inventory, &from, &[], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    let (x, y, rotation) = inventory
        .first_place_for_new(&ring, Holder::Inventory, Rotation::None)
        .unwrap();
    assert_eq!(held.rotation, rotation);
    assert_eq!(
        aim,
        Target::Cells {
            holder: Holder::Inventory,
            x: x as i32,
            y: y as i32,
            allowed: true
        }
    );
    assert_eq!(
        super::super::drop_move(&inventory, held, aim),
        Some((Holder::Inventory, x, y, rotation))
    );
}

#[test]
fn from_the_own_grid_to_the_ground_or_the_latest_bag() {
    let inventory = carrying(&[ItemKind::Pouch, ItemKind::Key, ItemKind::Bag]);
    let from = QuickFrom::Carried(id(2));
    let (_, aim) = quick_target(&inventory, &from, &[], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    assert_eq!(aim, Target::Drop { allowed: true });
    assert_eq!(
        quick_target(&inventory, &from, &[], LIMITS, (false, false)),
        Some(Err(QuickRefused::NoGround))
    );
    // The last opened or raised is the latest.
    let (held, aim) = quick_target(&inventory, &from, &[id(1), id(3)], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    assert_eq!(
        super::super::drop_move(&inventory, held, aim),
        Some((Holder::Inside(id(3)), 0, 0, Rotation::None))
    );
}

#[test]
fn a_bag_never_goes_into_itself() {
    let inventory = carrying(&[ItemKind::Bag, ItemKind::Pouch]);
    let from = QuickFrom::Carried(id(2));
    // Its own panel is the latest: the one before it is used.
    let (held, aim) = quick_target(&inventory, &from, &[id(1), id(2)], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    assert_eq!(
        super::super::drop_move(&inventory, held, aim),
        Some((Holder::Inside(id(1)), 0, 0, Rotation::None))
    );
    // Only its own panel is open: onto the ground.
    let (_, aim) = quick_target(&inventory, &from, &[id(2)], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    assert_eq!(aim, Target::Drop { allowed: true });
}

#[test]
fn from_a_bag_to_the_own_grid() {
    let mut inventory = carrying(&[ItemKind::Pouch, ItemKind::Key]);
    inventory
        .move_item(id(2), Holder::Inside(id(1)), 0, 0, Rotation::None)
        .unwrap();
    let from = QuickFrom::Carried(id(2));
    let (held, aim) = quick_target(&inventory, &from, &[id(1)], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    let (to, ..) = super::super::drop_move(&inventory, held, aim).unwrap();
    assert_eq!(to, Holder::Inventory);
}

#[test]
fn nothing_for_what_is_worn_or_in_the_bin() {
    let mut inventory = carrying(&[ItemKind::Ring]);
    assert!(inventory.to_bin(id(1)));
    let from = QuickFrom::Carried(id(1));
    assert_eq!(
        quick_target(&inventory, &from, &[], LIMITS, (true, false)),
        None
    );
}

#[test]
fn something_carried_that_can_be_worn_goes_on() {
    let inventory = carrying(&[ItemKind::Ring]);
    let from = QuickFrom::Carried(id(1));
    let (held, aim) = quick_target(&inventory, &from, &[], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    assert_eq!(held.id, id(1));
    assert_eq!(
        aim,
        Target::Body {
            allowed: true,
            at: WearAt::Usual
        }
    );
}

#[test]
fn something_worn_comes_off_into_the_own_grid() {
    let mut inventory = carrying(&[ItemKind::Ring]);
    inventory.wear(id(1)).unwrap();
    let from = QuickFrom::Carried(id(1));
    let (held, aim) = quick_target(&inventory, &from, &[id(9)], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    let (to, ..) = super::super::drop_move(&inventory, held, aim).unwrap();
    assert_eq!(to, Holder::Inventory);
}

#[test]
fn a_key_on_a_tied_keyring_comes_into_the_own_grid() {
    let mut inventory = carrying(&[ItemKind::Belt, ItemKind::Keyring, ItemKind::Key]);
    inventory.wear(id(1)).unwrap();
    inventory.tie_bag(id(2), 0).unwrap();
    inventory
        .move_item(id(3), Holder::Inside(id(2)), 0, 0, Rotation::None)
        .unwrap();
    let from = QuickFrom::Carried(id(3));
    let (held, aim) = quick_target(&inventory, &from, &[], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    let (to, ..) = super::super::drop_move(&inventory, held, aim).unwrap();
    assert_eq!(to, Holder::Inventory);
}

#[test]
fn a_belt_bag_goes_on_the_belt_or_moves_as_usual() {
    let mut inventory = carrying(&[ItemKind::Belt, ItemKind::Pouch, ItemKind::Pouch]);
    inventory.wear(id(1)).unwrap();
    let from = QuickFrom::Carried(id(2));
    let (_, aim) = quick_target(&inventory, &from, &[], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    assert_eq!(
        aim,
        Target::BagSlot {
            slot: 0,
            allowed: true
        }
    );
    // A Common belt has one slot, and the other is no better: onto the ground.
    inventory.tie_bag(id(2), 0).unwrap();
    let from = QuickFrom::Carried(id(3));
    let (_, aim) = quick_target(&inventory, &from, &[], LIMITS, (true, false))
        .unwrap()
        .unwrap();
    assert_eq!(aim, Target::Drop { allowed: true });
}

#[test]
fn from_the_ground_onto_the_body_with_no_room_in_the_pack() {
    let mut inventory = Inventory::default();
    let full = (100..2000).any(|n| {
        let stone = Item::new(id(n), ItemKind::Stone);
        let ids = &mut shared::id::stand_ins();
        inventory.give(stone, StackLimits::NONE, ids).is_err()
    });
    assert!(full);
    let quick = |kind| {
        let from = QuickFrom::Ground(Box::new(Item::new(id(9), kind)));
        quick_target(&inventory, &from, &[], LIMITS, (true, false)).unwrap()
    };
    let (held, aim) = quick(ItemKind::Ring).unwrap();
    let at = WearAt::Usual;
    assert_eq!(held.id, id(9));
    assert_eq!(aim, Target::Body { allowed: true, at });
    // What can't be worn is refused as it was.
    let why = QuickRefused::Move(MoveRefused::NoRoom);
    assert_eq!(quick(ItemKind::Key).unwrap_err(), why);
}

#[test]
fn out_of_a_chest_into_the_own_grid_and_into_an_open_one() {
    let chest = Benches::id_of((3, 4), false);
    let inventory = carrying(&[ItemKind::Stone, ItemKind::Key]);
    let out_of = |kind| {
        let from = QuickFrom::stock(chest, &Item::new(id(9), kind));
        assert!(matches!(from, QuickFrom::Bench { with, .. } if with == chest));
        quick_target(&inventory, &from, &[chest], LIMITS, (true, false))
            .unwrap()
            .unwrap()
    };
    // Onto a stack first, else in a free place.
    let onto_the_key = Target::Stack {
        onto: id(2),
        allowed: true,
    };
    assert_eq!(out_of(ItemKind::Key).1, onto_the_key);
    let (held, aim) = out_of(ItemKind::Ring);
    assert!(super::super::drop_move(&inventory, held, aim).is_some());
    // Something carried goes into it while it is open, and on the ground after.
    let from = QuickFrom::Carried(id(2));
    let quick = |open: &[Id]| quick_target(&inventory, &from, open, LIMITS, (true, false));
    assert_eq!(quick(&[chest]).unwrap().unwrap().1, Target::Someone(chest));
    let ground = Target::Drop { allowed: true };
    assert_eq!(quick(&[]).unwrap().unwrap().1, ground);
}
