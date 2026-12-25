//! Turning: the way faced changes at once, what is seen once a tick.

use shared::difficulty::Difficulty;
use shared::facing::Heading;
use shared::protocol::ClientMessage;
use shared::spot::Spot;

use crate::connections::answer;
use crate::connections::tests::TestClient;

/// How many cells of their level the player remembers.
fn remembered(test: &TestClient) -> u32 {
    let visit = test.client.visit.as_ref().expect("on a level");
    let memory = &test.client.character.memory[&visit.id()][&visit.index()];
    memory.values().map(|mask| mask.count_ones()).sum()
}

fn has_turned(test: &TestClient) -> bool {
    test.client.visit.as_ref().unwrap().has_turned()
}

#[test]
fn turning_round_and_round_looks_once() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::SetDifficulty(Difficulty::Hard)]);
    test.enter_a_castle();
    let ways = [Heading::EAST, Heading::SOUTH, Heading::WEST, Heading::NORTH];
    test.send(&[ClientMessage::Face(ways[3])]);
    let before = remembered(&test);
    // However often they turn, nothing is worked out until the tick's end.
    for way in ways.into_iter().cycle().take(20) {
        test.client.face(way);
        assert_eq!(test.client.heading, way, "faced at once");
    }
    assert_eq!(remembered(&test), before);
    assert!(has_turned(&test));
    // Looking each way in turn, they see what was beside and behind them.
    for way in ways {
        test.client.face(way);
        assert!(test.client.look_round());
        assert!(!has_turned(&test));
        // Facing the same way again is no turn.
        test.client.face(way);
        assert!(!has_turned(&test));
    }
    assert!(remembered(&test) > before);
}

/// On Hard only what is faced is seen: a move is seen from facing the way it
/// goes, not the way they faced before it.
#[test]
fn a_move_is_looked_at_the_way_it_goes() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::SetDifficulty(Difficulty::Hard)]);
    test.enter_a_castle();
    let visit = test.client.visit.as_mut().unwrap();
    let (x, y) = visit.room_to_walk_east(1);
    visit.move_for_test((x, y));
    test.client.face(Heading::WEST);
    assert!(test.client.look_round());
    let before = remembered(&test);
    let (map, to) = (test.client_map(), Spot::middle_of((x + 1, y)));
    let options = test.options();
    // Sent and taken, but without the tick's end, which would look again.
    answer(
        &mut test.client,
        ClientMessage::Move { map, number: 1, to },
        &mut test.world,
        &mut test.accounts,
        &options,
        None,
    );
    test.let_time_pass();
    assert_eq!(test.client.visit.as_ref().unwrap().spot(), to);
    assert_eq!(test.client.heading, Heading::EAST);
    assert!(!has_turned(&test), "nothing is left to look at");
    assert!(remembered(&test) > before);
}
