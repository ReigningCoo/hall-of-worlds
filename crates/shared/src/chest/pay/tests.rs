use super::super::{Chest, Storage, Stored};
use crate::id::Id;
use crate::item::{Item, ItemKind};

fn chest_with(coins: &[(ItemKind, u32)]) -> Stored {
    let mut stored = Stored::new(Storage::Chest(Chest::Large));
    for (n, (kind, count)) in coins.iter().enumerate() {
        let item = Item {
            count: *count,
            ..Item::new(Id::for_test(n as u128 + 1), *kind)
        };
        stored.put(item).unwrap();
    }
    stored
}

fn ids() -> impl FnMut() -> Id {
    let mut next = 100;
    move || {
        next += 1;
        Id::for_test(next)
    }
}

#[test]
fn coins_are_paid_highest_first_with_change_back() {
    let mut stored = chest_with(&[(ItemKind::CopperCoin, 5), (ItemKind::SilverCoin, 1)]);
    assert_eq!(stored.coins_to_spend(), 105);
    assert!(stored.pay_coins(41, 1_000, None, &mut ids()));
    assert_eq!(stored.coins_to_spend(), 64);
    let silver = stored
        .items()
        .filter(|item| item.kind == ItemKind::SilverCoin);
    assert_eq!(silver.count(), 0, "the silver was broken");
}

#[test]
fn too_few_coins_pay_nothing() {
    let mut stored = chest_with(&[(ItemKind::CopperCoin, 5)]);
    assert!(!stored.pay_coins(6, 1_000, None, &mut ids()));
    assert_eq!(stored.coins_to_spend(), 5);
    assert!(stored.pay_coins(0, 1_000, None, &mut ids()));
}

#[test]
fn locked_coins_in_a_chest_are_left_there() {
    let mut stored = chest_with(&[(ItemKind::CopperCoin, 5), (ItemKind::GoldCoin, 1)]);
    let gold = Id::for_test(2);
    let lying = stored.items_mut().find(|item| item.id == gold);
    lying.expect("put in").locked = true;
    assert_eq!(stored.coins_to_spend(), 5);
    assert!(!stored.pay_coins(6, 1_000, None, &mut ids()));
    assert!(stored.pay_coins(5, 1_000, None, &mut ids()));
    let left: Vec<_> = stored.items().map(|item| (item.id, item.locked)).collect();
    assert_eq!(left, [(gold, true)]);
}
