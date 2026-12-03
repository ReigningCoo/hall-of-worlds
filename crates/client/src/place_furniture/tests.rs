use shared::door::Side;
use shared::id::Id;
use shared::item::{Item, ItemKind};

use super::choose::next_after;
use super::panel::clockwise;

#[test]
fn next_goes_round_the_pieces() {
    let items: Vec<Item> = (1..=3)
        .map(|n| Item::new(Id::for_test(n), ItemKind::Chair))
        .collect();
    let refs: Vec<&Item> = items.iter().collect();
    let id = |n| Some(Id::for_test(n));
    assert_eq!(next_after(&refs, None), id(1));
    assert_eq!(next_after(&refs, id(1)), id(2));
    assert_eq!(next_after(&refs, id(3)), id(1));
    // One no longer there: the first.
    assert_eq!(next_after(&refs, id(9)), id(1));
    assert_eq!(next_after(&[], id(1)), None);
}

#[test]
fn turn_goes_all_the_way_round() {
    let mut side = Side::South;
    for _ in 0..4 {
        side = clockwise(side);
    }
    assert_eq!(side, Side::South);
    assert_eq!(clockwise(Side::North), Side::East);
}
