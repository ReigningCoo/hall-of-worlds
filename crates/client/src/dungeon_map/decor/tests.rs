use shared::decor::Hanging;
use shared::door::Side;

use super::*;

/// The wall is seen from both sides, but what hangs on it only from its own.
#[test]
fn a_hanging_is_seen_with_the_cell_in_front() {
    let hanging = Decor::Wall {
        wall: (4, 4),
        face: Side::North,
        hanging: Hanging::Tapestry,
    };
    assert_eq!(seen_with(&hanging), vec![(4, 3)]);
}

#[test]
fn each_way_of_facing_is_drawn_anew() {
    let sides = [Side::North, Side::East, Side::South, Side::West];
    let turns = sides.map(|side| turn_of(turn_to(side)));
    for (index, turn) in turns.iter().enumerate() {
        assert!(!turns[..index].contains(turn), "{:?}", sides[index]);
    }
}
