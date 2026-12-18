use super::*;
use crate::inn::own_room_at;

#[test]
fn both_in_the_open_room_on_free_floor_apart() {
    let Welcome {
        start,
        keeper,
        door,
    } = welcome();
    let up = level(UPSTAIRS).unwrap().level;
    assert_eq!(own_room_at(UPSTAIRS, start), Some(OPEN_TIER));
    assert_eq!(own_room_at(UPSTAIRS, keeper), Some(OPEN_TIER));
    assert_eq!(up.cell(door.0, door.1), Cell::Door);
    assert!(is_free(&up, start.0, start.1) && is_free(&up, keeper.0, keeper.1));
    assert!((keeper.0 - door.0).abs().max((keeper.1 - door.1).abs()) == 1);
    // Apart, though only a step in a Simple Room with its two beds (owner's
    // layout, 2026-12-18), the character as far in as it goes.
    assert!((start.0 - keeper.0).abs() + (start.1 - keeper.1).abs() >= 1);
    assert!((start.0 - door.0).abs().max((start.1 - door.1).abs()) >= 2);
}
