//! Looking about for secret doors (hidden pois plan PR 3):
//! `Client::keep_search` with `unfound_secret_doors` and `learn_secret_doors`.

use shared::door::Side;
use shared::dungeon::Cell;
use shared::protocol::ClientMessage;

use crate::connections::tests::TestClient;

/// A second's action ticks.
const SECOND: u64 = shared::energy::ACTION_TICKS_PER_SECOND as u64;

/// Into a castle beside one of its doors with floor either side, made secret
/// and not known: the door, and the side of it the player stands on (north
/// or west).
fn beside_a_secret_door(test: &mut TestClient) -> ((i64, i64), Side) {
    test.enter_a_castle();
    let visit = test.client.visit.as_ref().unwrap();
    let level = &visit.level.level;
    let floor = |at: (i64, i64)| level.cell(at.0, at.1) == Cell::Floor;
    let (door, side) = (visit.doors.keys().copied())
        .filter(|&(x, y)| level.cell(x, y) == Cell::Door)
        .find_map(|at| {
            let (near, far) = match level.opening_runs_east_west(at.0, at.1) {
                true => (Side::North, Side::South),
                false => (Side::West, Side::East),
            };
            // Two cells of floor on the player's side, for one two cells off.
            let room = floor(near.beside(at)) && floor(near.beside(near.beside(at)));
            (room && floor(far.beside(at))).then_some((at, near))
        })
        .expect("a castle has a door with room before it");
    let (x, y) = side.beside(door);
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    let (x, y) = door;
    test.send(&[ClientMessage::DevSetCell {
        x,
        y,
        cell: Cell::SecretDoor,
    }]);
    test.client.character.doors.clear();
    (door, side)
}

/// Looks about for `seconds` seconds from second 1: the first second a
/// door was found in, if any.
fn look_about(test: &mut TestClient, seconds: u64) -> Option<u64> {
    let before = test.client.character.doors.clone();
    (1..=seconds).find(|&second| {
        assert!(test.client.keep_search(&mut test.world, second * SECOND));
        test.client.character.doors != before
    })
}

#[test]
fn searching_finds_a_secret_door_within_touching_distance() {
    let mut test = TestClient::new();
    let (door, _) = beside_a_secret_door(&mut test);
    assert_eq!(super::unfound_secret_doors(&test.client), [door]);
    test.client.toggle_search();
    let found = look_about(&mut test, 600).expect("found within 10 minutes at 5% a second");
    // Known from then on.
    assert!(super::unfound_secret_doors(&test.client).is_empty());
    // Searching a long while: practised Observation.
    let observation = shared::facing::observation_skill();
    assert!(found < 5 || test.client.sheet.skills.practice(observation) > 0);
}

/// Asks to walk into the door from beside it, and whether the cell it is in
/// was sent again.
fn sent_again(test: &mut TestClient, door: (i64, i64)) -> bool {
    use shared::protocol::{ServerMessage, level_chunk};
    let (chunk, bit) = level_chunk(door.0, door.1);
    let answers = test.move_to(shared::spot::Spot::middle_of(door));
    answers.iter().any(|answer| match answer {
        ServerMessage::LevelCells(cells) => cells.chunk == chunk && cells.mask & (1 << bit) != 0,
        _ => false,
    })
}

#[test]
fn walking_into_a_secret_door_tells_nothing_until_it_is_found() {
    let mut test = TestClient::new();
    let (door, _) = beside_a_secret_door(&mut test);
    assert!(!sent_again(&mut test, door), "as any wall");
    assert!(super::learn_secret_doors(&mut test.client, &[door]));
    test.send(&[]);
    assert!(sent_again(&mut test, door), "a shut door, told as it hangs");
}

#[test]
fn a_secret_door_two_cells_off_is_never_found() {
    let mut test = TestClient::new();
    let (door, side) = beside_a_secret_door(&mut test);
    let (x, y) = side.beside(side.beside(door));
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    assert_eq!(test.client.visit.as_ref().unwrap().position(), (x, y));
    test.client.toggle_search();
    assert_eq!(look_about(&mut test, 2_000), None);
}

#[test]
fn a_secret_door_is_found_now_and_then_without_searching() {
    let mut test = TestClient::new();
    beside_a_secret_door(&mut test);
    assert!(!test.client.searching());
    // 0.5% a second at Perception 100: about one in 200 seconds.
    assert!(look_about(&mut test, 6_000).is_some());
}
