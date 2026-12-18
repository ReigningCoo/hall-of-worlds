use super::*;
use crate::id::Id;
use crate::item::{Holder, Inventory, Item, ItemKind, Placed, Rotation, StackLimits};
use crate::site::BuildingKind;

fn id(n: u128) -> Id {
    Id::for_test(n)
}

fn at(item: Item, x: u8) -> Placed {
    Placed {
        item,
        x,
        y: 0,
        rotation: Rotation::None,
    }
}

fn counted(kind: ItemKind, count: u32, n: u128) -> Item {
    Item {
        count,
        ..Item::new(id(n), kind)
    }
}

/// Three stones stacked (1 at the bottom, 3 on top) and a lone stone.
fn stones() -> Inventory {
    let mut stack = Item::new(id(1), ItemKind::Stone);
    stack.put_on(Item::new(id(2), ItemKind::Stone));
    stack.put_on(Item::new(id(3), ItemKind::Stone));
    Inventory {
        items: vec![at(stack, 0), at(Item::new(id(4), ItemKind::Stone), 3)],
        ..Inventory::default()
    }
}

/// Room for any number of stones in a stack.
fn roomy() -> StackLimits {
    StackLimits {
        grams_per_cell: 1_000_000,
        most: 99,
    }
}

fn stand_in() -> impl FnMut() -> Id {
    let mut next = 1000;
    move || {
        next += 1;
        Id::for_test(next)
    }
}

#[test]
fn a_member_from_inside_a_stack_is_one_thing_alone() {
    let mut carried = stones();
    let middle = carried.share_of(Share::one(id(2))).unwrap();
    assert_eq!((middle.id, middle.count()), (id(2), 1));
    let bottom = carried.share_of(Share::one(id(1))).unwrap();
    assert_eq!(bottom.count(), 1, "never what is above it");
    let taken = carried.take_share(Share::one(id(2)), &mut stand_in());
    assert_eq!(taken.map(|item| item.id), Some(id(2)));
    assert!(carried.member(id(2)).is_none());
    // The other two stay stacked.
    assert_eq!(carried.find(id(1)).map(Item::count), Some(2));
}

#[test]
fn shares_survive_sorting_and_stacking_either_way() {
    let mut carried = stones();
    let shares = [Share::one(id(4))];
    let before = carried.clone();
    carried.sort_grid(Holder::Inventory, roomy());
    assert_eq!(follow_shares(&shares, &before, &carried), [Some(shares[0])]);
    assert_eq!(carried.items.len(), 1, "all four in one stack");
    // Priced alone, not as the stack.
    let mut trade = ShopTrade::new(id(99));
    trade.selling.push(shares[0]);
    let one = trade.totals(&[], &stones(), Rates::default(), BuildingKind::Blacksmith);
    let after = trade.totals(&[], &carried, Rates::default(), BuildingKind::Blacksmith);
    assert_eq!(one, after);
    // The lone one with the stack put on it.
    let mut carried = stones();
    let before = carried.clone();
    (carried.stack_onto(id(1), id(4), roomy(), &mut stand_in())).unwrap();
    assert_eq!(follow_shares(&shares, &before, &carried), [Some(shares[0])]);
    assert_eq!(carried.find(id(4)).map(Item::count), Some(4));
    assert_eq!(
        carried.share_of(shares[0]).map(|item| item.count()),
        Some(1)
    );
}

#[test]
fn a_counted_share_follows_its_stack_into_a_look_alike() {
    let mut carried = Inventory {
        items: vec![
            at(counted(ItemKind::CopperCoin, 5, 1), 0),
            at(counted(ItemKind::CopperCoin, 3, 2), 2),
        ],
        ..Inventory::default()
    };
    let shares = [Share {
        item: id(2),
        count: 2,
    }];
    let before = carried.clone();
    carried.sort_grid(Holder::Inventory, StackLimits::default());
    let followed = follow_shares(&shares, &before, &carried);
    assert_eq!(
        followed,
        [Some(Share {
            item: id(1),
            count: 2
        })]
    );
    // Part of it taken off, the rest left.
    let part = carried
        .take_share(followed[0].unwrap(), &mut stand_in())
        .unwrap();
    assert_eq!(part.count, 2);
    assert_eq!(carried.find(id(1)).map(|item| item.count), Some(6));
}

#[test]
fn counts_are_kept_within_what_is_carried_and_gone_things_drop() {
    let carried = Inventory {
        items: vec![at(counted(ItemKind::CopperCoin, 3, 1), 0)],
        ..Inventory::default()
    };
    let shares = [
        Share {
            item: id(1),
            count: 2,
        },
        Share {
            item: id(1),
            count: 2,
        },
        Share::one(id(7)),
    ];
    let followed = follow_shares(&shares, &carried, &carried);
    assert_eq!(
        followed,
        [
            Some(Share {
                item: id(1),
                count: 3
            }),
            None,
            None
        ]
    );
    assert!(
        carried
            .share_of(Share {
                item: id(1),
                count: 4
            })
            .is_none()
    );
}

#[test]
fn an_offer_of_part_of_a_stack_fits_as_one() {
    let carried = stones();
    let mut side = Side::default();
    let first = side.first_free(Share::one(id(2)), &carried).unwrap();
    side.offer(first, &carried).unwrap();
    let next = side.first_free(Share::one(id(3)), &carried).unwrap();
    side.offer(next, &carried).unwrap();
    let mut left = carried.clone();
    let items = side.hand_over(&mut left, &mut stand_in()).unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(left.find(id(1)).map(Item::count), Some(1));
}

#[test]
fn what_is_locked_drops_out_of_a_trade() {
    let before = stones();
    let mut after = before.clone();
    assert!(after.set_locked(id(4), true));
    let shares = [Share::one(id(4)), Share::one(id(3))];
    let followed = follow_shares(&shares, &before, &after);
    assert_eq!(followed, vec![None, Some(Share::one(id(3)))]);
}
