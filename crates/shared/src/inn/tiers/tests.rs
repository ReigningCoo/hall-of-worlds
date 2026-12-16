use super::*;
use crate::mob::Occupation;

#[test]
fn the_open_tier_is_had_and_the_rest_bought_one_by_one() {
    let none = RoomTiers::default();
    assert!(none.has(OPEN_TIER));
    assert!(!none.has(0) && !none.has(2) && !none.has(CORNER_TIER + 1));
    assert_eq!(none.owned().collect::<Vec<_>>(), vec![1]);
    let some = none.with(3);
    assert!(some.has(3) && !some.has(2));
    assert_eq!(some.with(2).owned().collect::<Vec<_>>(), vec![1, 2, 3]);
    assert!(none.is_default() && !some.is_default());
    // Nothing past the largest, nor the open one, is ever bought.
    assert_eq!(none.with(CORNER_TIER + 1), none);
    assert_eq!(none.with(OPEN_TIER), none);
}

#[test]
fn larger_rooms_cost_more_and_the_open_one_nothing() {
    assert_eq!(room_price(OPEN_TIER), None);
    assert_eq!(room_price(CORNER_TIER + 1), None);
    let prices: Vec<u64> = tiers_for_sale().filter_map(room_price).collect();
    assert_eq!(prices.len(), usize::from(CORNER_TIER - OPEN_TIER));
    assert!(prices.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn garrick_and_the_barkeeps_sell_rooms() {
    assert!(sells_rooms(Occupation::Innkeeper));
    assert!(sells_rooms(Occupation::Barkeep));
    assert!(!sells_rooms(Occupation::Cook));
}
