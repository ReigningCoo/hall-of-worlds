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
    // He has a few steps to walk to them.
    assert!((start.0 - keeper.0).abs().max((start.1 - keeper.1).abs()) >= 2);
}
