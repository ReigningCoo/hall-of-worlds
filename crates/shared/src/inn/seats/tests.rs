use super::*;
use std::collections::HashSet;

#[test]
fn every_seat_has_a_table_and_there_are_about_200() {
    let seats = seats();
    let chairs_and_benches: usize = furnish::pieces(GROUND, &rooms(GROUND))
        .iter()
        .filter(|piece| is_seat(piece.furniture))
        .map(|piece| piece.cells().count())
        .sum();
    assert_eq!(seats.len(), chairs_and_benches, "a seat with no table");
    assert!((180..=240).contains(&seats.len()), "{} seats", seats.len());
}

#[test]
fn no_seat_is_listed_twice_and_tables_are_numbered_densely() {
    let seats = seats();
    let cells: HashSet<_> = seats.iter().map(|seat| seat.at).collect();
    assert_eq!(cells.len(), seats.len());
    let tables: HashSet<_> = seats.iter().map(|seat| seat.table).collect();
    assert_eq!(tables.len(), tables.iter().max().unwrap() + 1);
}

#[test]
fn the_armchairs_belong_to_their_fires_and_the_stools_to_the_bar() {
    let seats = seats();
    let table_of = |at| seats.iter().find(|seat| seat.at == at).unwrap().table;
    let fire = super::super::spots::FRONT_FIREPLACES[0];
    assert_eq!(
        table_of((fire.x, fire.y - 2)),
        table_of((fire.x + 2, fire.y - 2))
    );
    let bar_y = super::super::spots::BAR.y + 1;
    // The counter's runs: 11 to 13 (no stool before 11), then 14 to 16.
    assert_eq!(table_of((12, bar_y)), table_of((13, bar_y)));
    assert_ne!(table_of((13, bar_y)), table_of((14, bar_y)));
    assert_eq!(table_of((14, bar_y)), table_of((16, bar_y)));
}
