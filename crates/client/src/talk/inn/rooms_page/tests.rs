use shared::inn::RoomTiers;
use shared::lang::{Lang, Language};

use super::{RoomRow, rows};

fn rows_of(had: RoomTiers) -> Vec<(u8, String, RoomRow)> {
    rows(had, &Lang::new(Language::English))
}

#[test]
fn every_room_is_listed_by_name() {
    let names: Vec<String> = rows_of(RoomTiers::default())
        .into_iter()
        .map(|r| r.1)
        .collect();
    let want = [
        "Simple Room",
        "Comfortable Room",
        "Fine Room",
        "Luxury Suite",
    ];
    assert_eq!(names, want);
}

#[test]
fn the_simple_room_is_owned_and_the_rest_for_sale() {
    let rows: Vec<(u8, RoomRow)> = (rows_of(RoomTiers::default()).into_iter())
        .map(|(tier, _, row)| (tier, row))
        .collect();
    assert_eq!(rows[0], (1, RoomRow::Owned));
    assert_eq!(rows[1], (2, RoomRow::ForSale("50 silver".into())));
    assert!(matches!(rows[2], (3, RoomRow::ForSale(_))));
    assert!(matches!(rows[3], (4, RoomRow::ForSale(_))));
}

#[test]
fn smaller_rooms_are_not_for_sale() {
    let had = RoomTiers::default().with(3);
    let rows: Vec<RoomRow> = rows_of(had).into_iter().map(|r| r.2).collect();
    assert_eq!(rows[0], RoomRow::Smaller);
    assert_eq!(rows[1], RoomRow::Smaller);
    assert_eq!(rows[2], RoomRow::Owned);
    assert!(matches!(rows[3], RoomRow::ForSale(_)));
}

#[test]
fn with_the_suite_nothing_is_for_sale() {
    let had = RoomTiers::default().with(4);
    let rows: Vec<RoomRow> = rows_of(had).into_iter().map(|r| r.2).collect();
    assert_eq!(
        rows[..3],
        [RoomRow::Smaller, RoomRow::Smaller, RoomRow::Smaller]
    );
    assert_eq!(rows[3], RoomRow::Owned);
}
