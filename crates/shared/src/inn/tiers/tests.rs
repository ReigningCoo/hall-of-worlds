use super::*;
use crate::mob::Occupation;

#[test]
fn one_room_at_a_time_the_open_one_until_a_larger_is_bought() {
    let none = RoomTiers::default();
    assert_eq!(none.current(), OPEN_TIER);
    assert!(none.has(OPEN_TIER));
    assert!(!none.has(0) && !none.has(2) && !none.has(CORNER_TIER + 1));
    let three = none.with(3);
    assert_eq!(three.current(), 3);
    assert!(three.has(3) && !three.has(OPEN_TIER) && !three.has(2));
    assert_eq!(three.with(CORNER_TIER).current(), CORNER_TIER);
    assert!(none.is_default() && !three.is_default());
    // Nothing past the largest, nor the open one, is ever bought.
    assert_eq!(none.with(CORNER_TIER + 1), none);
    assert_eq!(three.with(OPEN_TIER), three);
}

#[test]
fn only_larger_rooms_may_be_bought() {
    let none = RoomTiers::default();
    assert!(!none.may_buy(OPEN_TIER));
    assert!((2..=CORNER_TIER).all(|tier| none.may_buy(tier)));
    let three = none.with(3);
    assert!(!three.may_buy(2) && !three.may_buy(3) && three.may_buy(4));
    assert!(!three.may_buy(CORNER_TIER + 1));
}

#[test]
fn old_saves_with_several_bought_have_the_largest() {
    // Saved before one room at a time: tiers 2 and 3 both bought.
    let old: RoomTiers = ron::from_str("(bought: 12)").expect("loads");
    assert_eq!(old.current(), 3);
    assert!(old.has(3) && !old.has(2));
    assert!(old.may_buy(4) && !old.may_buy(2));
}

#[test]
fn every_room_has_a_name() {
    let lang = crate::lang::Lang::new(crate::lang::Language::English);
    for tier in OPEN_TIER..=CORNER_TIER {
        assert!(lang.has(&room_name_id(tier)), "{tier}");
    }
    for why in [
        RoomRefusal::Smaller,
        RoomRefusal::StandingInRoom,
        RoomRefusal::NoBedFor,
    ] {
        assert!(lang.has(why.message()), "{why:?}");
    }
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
