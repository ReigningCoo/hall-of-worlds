use shared::facing::Heading;
use shared::spell::{Look, Shown, Where};
use shared::spot::{CELL_SPAN, Spot};

use super::{along, as_seen};
use crate::connections::tests::TestClient;

#[test]
fn a_way_is_looked_at_every_half_cell_from_end_to_end() {
    let (from, to) = (Spot::middle_of((0, 0)), Spot::middle_of((5, -2)));
    let way: Vec<Spot> = along(from, to).collect();
    assert_eq!((way[0], way[way.len() - 1]), (from, to));
    for pair in way.windows(2) {
        let (dx, dy) = (pair[1].x - pair[0].x, pair[1].y - pair[0].y);
        assert!(dx.abs().max(dy.abs()) <= CELL_SPAN / 2);
    }
    assert!(along(from, from).all(|spot| spot == from));
}

/// A player in a castle, where they stand, and a spot they can't see.
pub(in crate::connections) fn in_a_castle() -> (TestClient, Spot, Spot) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let visit = test.client.visit.as_mut().unwrap();
    let (left, top, wide, high) = visit.cells().bounds();
    let hidden = (top..top + high)
        .flat_map(|y| (left..left + wide).map(move |x| (x, y)))
        .find(|&(x, y)| visit.cells().is_walkable(x, y) && !visit.can_see(x, y));
    let here = Spot::middle_of(visit.position());
    (test, here, Spot::middle_of(hidden.expect("another room")))
}

fn shown(place: Where, from: Spot, hits: Vec<Spot>) -> Shown {
    Shown {
        place,
        count: 1,
        from,
        height: 0,
        heading: Heading(0),
        reach: 240,
        ends: Vec::new(),
        hits,
        look: Look::default(),
    }
}

#[test]
fn a_spell_out_of_sight_is_not_told() {
    let (mut test, _, hidden) = in_a_castle();
    for place in [Where::Touch, Where::Surround, Where::Point] {
        let news = shown(place, hidden, vec![hidden]);
        assert_eq!(as_seen(&mut test.client, &news), None);
    }
}

#[test]
fn one_hit_in_sight_from_out_of_it_gives_nobody_away() {
    let (mut test, here, hidden) = in_a_castle();
    let news = shown(Where::Surround, hidden, vec![here, hidden]);
    let seen = as_seen(&mut test.client, &news).unwrap();
    assert_eq!((seen.place, seen.from), (Where::Point, here));
    assert_eq!(seen.hits, [here]);
}

#[test]
fn one_in_sight_is_told_without_those_it_hit_out_of_it() {
    let (mut test, here, hidden) = in_a_castle();
    let news = shown(Where::Surround, here, vec![here, hidden]);
    let seen = as_seen(&mut test.client, &news).unwrap();
    assert_eq!((seen.place, seen.from), (Where::Surround, here));
    assert_eq!(seen.hits, [here]);
}
