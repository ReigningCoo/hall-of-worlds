use shared::item::{ItemKind, Rotation};
use uuid::Uuid;

use super::*;

const LIMITS: StackLimits = StackLimits {
    grams_per_cell: 2000,
    most: 3,
};

fn id(n: u128) -> Id {
    Id(Uuid::from_u128(n))
}

fn held() -> Held {
    Held {
        id: id(9),
        rotation: Rotation::None,
        grip: (0, 0),
    }
}

/// Takes a copper coin onto the one stack carried, of `count` coins.
fn onto_a_stack_of(count: u32) -> (bool, Inventory) {
    let mut carried = Inventory::default();
    for n in 0..count {
        let coin = Item::new(id(u128::from(n) + 1), ItemKind::CopperCoin);
        let new_id = &mut shared::id::stand_ins();
        carried.give(coin, LIMITS, new_id).expect("room");
    }
    let onto = id(1);
    let coin = Item::new(id(9), ItemKind::CopperCoin);
    let aim = Target::Stack {
        onto,
        allowed: true,
    };
    let new_id = &mut shared::id::stand_ins();
    let went = put_in_carried(coin, held(), aim, &mut carried, (LIMITS, new_id));
    (went, carried)
}

#[test]
fn it_goes_on_a_stack_with_room_for_it() {
    let (went, carried) = onto_a_stack_of(2);
    assert!(went);
    assert_eq!(carried.find(id(1)).map(Item::count), Some(3));
}

#[test]
fn it_stays_where_it_was_when_the_stack_is_full() {
    let (went, carried) = onto_a_stack_of(3);
    assert!(!went);
    assert_eq!(carried.find(id(1)).map(Item::count), Some(3));
}
